"""Check the training draft writer with a disposable checkout and mocked Git and GitHub."""
import base64
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import save

BASE, TREE, UPDATED, COMMIT = (c * 40 for c in "abcd")
BRANCH = "blasto-training/42-2"
DIRECTORY = "benchmarks/open-model/training-v2/generated"


class Save(unittest.TestCase):
    def setUp(self):
        root = Path(self.enterContext(TemporaryDirectory()))
        self.enterContext(patch.object(save, "ROOT", root))
        self.dest = root / DIRECTORY
        self.dest.parent.mkdir(parents=True)
        self.rows = [dict(id=key, kind="write", source="fixture", cases=[], task="fixture")
                     for key in ("train_pencils", "train_bus")]
        self.validate = Mock(return_value=self.rows)
        self.lessons = {row["id"]: {} for row in self.rows}
        module = SimpleNamespace(LESSONS=self.lessons, validate_verified=self.validate)
        self.enterContext(patch.dict(sys.modules, {"verify_teacher": module}))
        self.encoded = base64.b64encode(json.dumps(self.rows, separators=(",", ":")).encode()).decode()
        env = {"GITHUB_ACTIONS": "true", "GITHUB_EVENT_NAME": "workflow_dispatch",
               "GITHUB_REPOSITORY": "blastoinc/blasto", "GITHUB_REPOSITORY_ID": "1502668050",
               "GITHUB_ACTOR_ID": "2765230", "GITHUB_REPOSITORY_OWNER_ID": "372207722",
               "GITHUB_ACTOR": "blasto333", "GITHUB_TRIGGERING_ACTOR": "blasto333",
               "GITHUB_WORKFLOW_REF": "blastoinc/blasto/.github/workflows/training.yml@refs/heads/main",
               "GITHUB_REF": "refs/heads/main", "GITHUB_SHA": BASE, "GITHUB_RUN_ID": "42",
               "GITHUB_RUN_ATTEMPT": "2", "GH_TOKEN": "fake-token", "VERIFIED": self.encoded}
        self.enterContext(patch.dict(os.environ, env, clear=True))
        self.printed = self.enterContext(patch("builtins.print"))
        self.head, self.branch = BASE, COMMIT
        self.main = [BASE] * 3
        self.pr = {"number": 15, "draft": True}
        self.tracked = ""
        self.blocked = None
        self.posts = {}
        self.enterContext(patch("subprocess.check_output", side_effect=self.git))
        self.requests = self.enterContext(patch("subprocess.run", side_effect=self.gh))

    def git(self, cmd, **kwargs):
        self.assertNotIn("GH_TOKEN", kwargs["env"])
        if cmd == ["git", "rev-parse", "HEAD", "HEAD^{tree}"]:
            return f"{self.head}\n{TREE}\n"
        self.assertEqual(cmd, ["git", "ls-tree", "-rtz", "HEAD", "--", DIRECTORY.rsplit("/", 1)[0]])
        parents = [p for p in save.GENERATED.parents if p.parts]
        return "".join(f"040000 tree {TREE}\t{p.as_posix()}\0" for p in parents) + self.tracked

    def gh(self, cmd, *, input, **kwargs):
        self.assertEqual(cmd[:4], ["gh", "api", "--hostname", "github.com"])
        self.assertTrue(cmd[4].startswith("repos/blastoinc/blasto/"))
        endpoint = cmd[4].removeprefix("repos/blastoinc/blasto/")
        self.assertTrue(kwargs["check"])
        if input:
            self.assertEqual(cmd[5:], ["--method", "POST", "--input", "-"])
            self.assertNotIn(endpoint, self.posts)
            self.posts[endpoint] = json.loads(input)
        else:
            self.assertEqual(len(cmd), 5)
        if endpoint == self.blocked:
            raise subprocess.CalledProcessError(1, cmd, stderr="fake-token")
        if endpoint == "git/ref/heads/main":
            result = {"object": {"sha": self.main.pop(0)}}
        else:
            result = {"git/ref/heads/" + BRANCH: {"object": {"sha": self.branch}},
                      "git/trees": {"sha": UPDATED}, "git/commits": {"sha": COMMIT},
                      "git/refs": {}, "pulls": self.pr}[endpoint]
        return subprocess.CompletedProcess(cmd, 0, json.dumps(result))

    def test_new_single_row_files_only_on_a_fresh_draft_branch(self):
        save.main()
        self.validate.assert_called_once_with(self.encoded)
        self.assertEqual(list(self.posts), ["git/trees", "git/commits", "git/refs", "pulls"])
        self.assertEqual(self.posts["git/trees"], dict(base_tree=TREE, tree=[
            dict(path=f"{DIRECTORY}/{row['id']}.json", mode="100644", type="blob",
                 content=json.dumps([row], indent=2) + "\n") for row in self.rows]))
        self.assertEqual(self.posts["git/commits"]["parents"], [BASE])
        self.assertEqual(self.posts["git/commits"]["tree"], UPDATED)
        self.assertEqual(self.posts["git/refs"], {"ref": "refs/heads/" + BRANCH, "sha": COMMIT})
        pr = self.posts["pulls"]
        self.assertEqual((pr["head"], pr["base"]), (BRANCH, "main"))
        self.assertIs(pr["draft"], True)
        self.assertNotIn("fixture", pr["body"])
        self.assertFalse(self.dest.exists())
        self.assertFalse(self.main)

    def test_only_owner_dispatch_on_the_exact_checkout(self):
        for field in list(os.environ):
            if field != "VERIFIED":
                bad = "" if field == "GH_TOKEN" else "../invalid"
                with self.subTest(field=field), patch.dict(os.environ, {field: bad}), self.assertRaises(SystemExit):
                    save.main()
        self.head = COMMIT
        with self.assertRaises(SystemExit):
            save.main()
        self.requests.assert_not_called()
        self.validate.assert_not_called()

    def test_invalid_batch_or_unsafe_paths_fail_before_requests(self):
        row = self.rows[0]
        self.lessons["train_../outside"] = {}
        for rows in ([], [row, row], [{"id": "train_unknown"}], [{"id": "train_../outside"}]):
            self.validate.return_value = rows
            with self.subTest(rows=rows), self.assertRaises(SystemExit):
                save.main()
        self.validate.side_effect = ValueError("bad batch")
        with self.assertRaises(SystemExit):
            save.main()
        self.requests.assert_not_called()

    def test_never_replace_existing_or_unchecked_out_files(self):
        self.dest.mkdir()
        old = self.dest / "train_pencils.json"
        old.write_text("keep")
        with self.assertRaises(SystemExit):
            save.main()
        self.assertEqual(old.read_text(), "keep")
        old.unlink()
        for entry in [f"100644 blob {TREE}\t{DIRECTORY}/train_pencils.json",
                      f"120000 blob {TREE}\t{DIRECTORY}"]:
            self.tracked = entry + "\0"
            with self.assertRaises(SystemExit):
                save.main()
        self.requests.assert_not_called()

    @unittest.skipUnless(os.name == "posix", "Unix links")
    def test_refuse_linked_parents_and_dangling_output_links(self):
        outside = save.ROOT / "outside"
        outside.mkdir()
        self.dest.symlink_to(outside, target_is_directory=True)
        with self.assertRaises(SystemExit):
            save.main()
        self.dest.unlink()
        self.dest.mkdir()
        (self.dest / "train_pencils.json").symlink_to(outside / "missing")
        with self.assertRaises(SystemExit):
            save.main()
        self.assertFalse(list(outside.iterdir()))
        self.requests.assert_not_called()

    def test_stale_start_performs_no_writes(self):
        self.main[0] = COMMIT
        with self.assertRaisesRegex(SystemExit, "main changed"):
            save.main()
        self.assertFalse(self.posts)

    def test_main_changed_before_publishing(self):
        self.main[1] = COMMIT
        with self.assertRaisesRegex(SystemExit, "main changed"):
            save.main()
        self.assertNotIn("git/refs", self.posts)

    def test_existing_branch_is_never_updated(self):
        self.blocked = "git/refs"
        with self.assertRaisesRegex(SystemExit, "git/refs"):
            save.main()
        self.assertNotIn("pulls", self.posts)

    def test_branch_moved(self):
        self.branch = BASE
        with self.assertRaisesRegex(SystemExit, "review branch changed"):
            save.main()
        self.assertNotIn("pulls", self.posts)

    def test_manual_fallback_if_draft_is_blocked(self):
        self.blocked = "pulls"
        with self.assertRaisesRegex(SystemExit, "pulls"):
            save.main()
        message = self.printed.call_args.args[0]
        self.assertIn("compare/main..." + BRANCH, message)
        self.assertIn(COMMIT, message)
        self.assertNotIn("fake-token", message)

    def test_missing_draft_confirmation(self):
        self.pr["draft"] = False
        with self.assertRaisesRegex(SystemExit, "confirm the draft"):
            save.main()
        self.assertIn("compare/main..." + BRANCH, self.printed.call_args.args[0])


if __name__ == "__main__":
    unittest.main()
