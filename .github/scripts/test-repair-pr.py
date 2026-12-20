"""Exercise the draft PR writer without contacting GitHub or changing a branch."""
import base64
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("draft", Path(__file__).with_name("repair-pr.py"))
draft = importlib.util.module_from_spec(spec)
spec.loader.exec_module(draft)
BASE = "a" * 40
BRANCH = "blasto-repair/42-2"
INPUT = "guests + staff"
OUTPUT = "staff + guests"
TICKETS = """function seats(guests: u32, staff: u32): u32 {
    return guests + staff;
}
test(seats(0, 2) === 2);
function main(): void {}
"""
SHOP = """function total(price: i64, quantity: i64): i64 {
    return price * quantity;
}
function checkout(price: u16, quantity: u16): u32 {
    return checked_u32(total(i64(price), i64(quantity)));
}
function main(): void {}
"""
WEB = """function price(cents: u32, pct: u8): u32 {
    return checked_u32((u64(cents) * (100 - u64(pct))) / 100);
}
function main(): void {}
"""


def encoded(source):
    return base64.b64encode(source.encode()).decode()


class DraftTests(unittest.TestCase):
    def setUp(self):
        self.fixed = TICKETS.replace(INPUT, OUTPUT)
        self.main_sha = BASE
        self.head_sha = "new"
        self.writes = {}
        self.blocked = None
        env = {"GITHUB_REPOSITORY": draft.REPO, "GITHUB_SHA": BASE, "GITHUB_RUN_ID": "42",
               "GITHUB_RUN_ATTEMPT": "2", "GITHUB_REF": "refs/heads/main",
               "GITHUB_ACTOR": "blasto333", "GITHUB_TRIGGERING_ACTOR": "blasto333",
               "GITHUB_EVENT_NAME": "workflow_dispatch", "GH_TOKEN": "fixture",
               "EXAMPLE": "tickets", "VERIFIED_SOURCE": encoded(self.fixed)}
        self.enterContext(patch.dict(os.environ, env, clear=True))
        self.summary = self.enterContext(patch.object(draft, "summary"))
        self.enterContext(patch("subprocess.check_output", side_effect=self.git))
        self.enterContext(patch("subprocess.run", side_effect=self.gh))

    def git(self, command, **options):
        if command == ["git", "rev-parse", "HEAD", "HEAD^{tree}"]:
            return BASE + "\ntree\n"
        self.assertEqual(command[:3], ["git", "cat-file", "blob"])
        return {"HEAD:examples/tickets.blasto": TICKETS, "HEAD:examples/migration/cart.blasto": SHOP,
                "HEAD:examples/web.blasto": WEB}[command[3]].encode()

    def gh(self, command, *, input, **options):
        self.assertEqual(command[:4], ["gh", "api", "--hostname", "github.com"])
        endpoint = command[4].removeprefix(f"repos/{draft.REPO}/")
        if input:
            self.assertEqual(command[5:], ["--method", "POST", "--input", "-"])
            self.assertNotIn(endpoint, self.writes)
            self.writes[endpoint] = json.loads(input)
        else:
            self.assertEqual(len(command), 5)
        result = {"git/ref/heads/main": {"object": {"sha": self.main_sha}},
                  "git/ref/heads/" + BRANCH: {"object": {"sha": self.head_sha}},
                  "git/trees": {"sha": "updated"}, "git/commits": {"sha": "new"},
                  "git/refs": {}, "pulls": {"number": 10}}[endpoint]
        return subprocess.CompletedProcess(command, int(endpoint == self.blocked), json.dumps(result))

    def test_only_one_file_and_draft(self):
        draft.main()
        self.assertEqual(list(self.writes), ["git/trees", "git/commits", "git/refs", "pulls"])
        self.assertEqual(self.writes["git/trees"], {"base_tree": "tree", "tree": [{
            "type": "blob", "path": "examples/tickets.blasto", "mode": "100644",
            "content": self.fixed}]})
        self.assertEqual(self.writes["git/commits"]["parents"], [BASE])
        self.assertEqual(self.writes["git/refs"], {"ref": "refs/heads/" + BRANCH, "sha": "new"})
        self.assertIs(self.writes["pulls"]["draft"], True)
        self.assertEqual(self.writes["pulls"]["head"], BRANCH)
        self.assertEqual(self.writes["pulls"]["base"], "main")

    def test_eligible_helpers_only(self):
        for key, original, old, new in [
            ("shop", SHOP, "checked_u32(total(i64(price), i64(quantity)))", "u32(price) * u32(quantity)"),
            ("web", WEB, "100 - u64(pct)", "100 - u64(pct) + 0"),
        ]:
            updated = original.replace(old, new)
            self.assertEqual(draft.change(key, encoded(updated))[2], updated)
        with self.assertRaises(SystemExit):
            draft.change("shop", encoded(SHOP.replace("price * quantity", "price + quantity")))

    def test_rejects_invalid_input_before_writing(self):
        for key, value in [("EXAMPLE", "cart-demo"), ("EXAMPLE", "../other"),
                           ("GITHUB_TRIGGERING_ACTOR", "other"), ("GITHUB_RUN_ID", "x/y"),
                           ("GITHUB_REF", "refs/heads/dev"), ("VERIFIED_SOURCE", "??"),
                           ("VERIFIED_SOURCE", encoded("a" * (draft.LIMIT + 1)))]:
            with self.subTest(key=key), patch.dict(os.environ, {key: value}), self.assertRaises(SystemExit):
                draft.main()
        for bad in (TICKETS, self.fixed + "\n", TICKETS.replace("=== 2", "=== 3"),
                    self.fixed.replace("=== 2", "=== 3"), TICKETS.replace(INPUT, "1 // hidden"),
                    TICKETS.replace(INPUT, "1; console.log(1)"), TICKETS.replace(INPUT, "a\rb")):
            with self.assertRaises(SystemExit):
                draft.change("tickets", encoded(bad))
        self.assertFalse(self.writes)

    def test_stale_main(self):
        self.main_sha = "changed"
        with self.assertRaisesRegex(SystemExit, "main changed"):
            draft.main()
        self.assertFalse(self.writes)

    def test_branch_collision(self):
        self.blocked = "git/refs"
        with self.assertRaisesRegex(SystemExit, "git/refs"):
            draft.main()
        self.assertNotIn("pulls", self.writes)

    def test_branch_moved(self):
        self.head_sha = "other"
        with self.assertRaisesRegex(SystemExit, "review branch changed"):
            draft.main()
        self.assertNotIn("pulls", self.writes)

    def test_pr_creation_blocked(self):
        self.blocked = "pulls"
        with self.assertRaisesRegex(SystemExit, "pulls"):
            draft.main()
        self.assertIn("compare/main..." + BRANCH, self.summary.call_args.args[0])


if __name__ == "__main__":
    unittest.main()
