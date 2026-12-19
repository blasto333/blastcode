"""Unit checks plus opt-in Docker checks with trusted inputs only."""
import json
import os
from pathlib import Path
import unittest
from unittest.mock import patch

import isolate


class Limits(unittest.TestCase):
    def test_either_build_can_fail_after_check(self):
        for target in ("native", "wasi"):
            def run(*cmd, **kwargs):
                if cmd[:2] == ("blasto", "build") and (("--target" in cmd) == (target == "wasi")):
                    return [1, ""]
                return [0, ""]

            row = isolate._targets(run, "main.blasto", [[]], dict(compiled=False))
            self.assertFalse(row["compiled"])
            self.assertEqual(row["error"], "build " + target)
            self.assertNotIn(target, row)

    @patch("isolate.atexit.register")
    @patch("isolate.subprocess.check_output")
    def test_disposable(self, run, register):
        cid = isolate._container.__wrapped__()
        options = run.call_args.args[0]
        for required in ("--network=none", "--read-only", "--cap-drop=ALL", "--pull=never",
                         "--security-opt=no-new-privileges", "--user=10001:10001",
                         "--tmpfs=/tmp:exec,size=256m,mode=1777", "--ulimit=cpu=20",
                         "--ulimit=nproc=128", "--ulimit=fsize=33554432"):
            self.assertIn(required, options)
        self.assertFalse({"--mount", "-v", "--volume", "--privileged"} & set(options))
        self.assertIn(cid, register.call_args.args[1])

    @patch("isolate._container", return_value="local")
    @patch("isolate.subprocess.check_output")
    def test_answers_stay_outside(self, run, container):
        run.return_value = b'{"native":[[0,"answer"]],"wasi":[[0,"answer"]]}'
        row = isolate.evaluate("source", [[["input"], "answer"]])
        self.assertEqual(json.loads(run.call_args.kwargs["input"]), ["source", [["input"]]])
        self.assertEqual(row["passed"], 0)  # Missing output newline.


@unittest.skipUnless(os.getenv("SYNTAX08_DOCKER") == "1", "prepare the local image first")
class Integration(unittest.TestCase):
    def test_both_targets_and_inline_tests(self):
        source = (Path(__file__).resolve().parents[3] / "examples/gate.blasto").read_text()
        cases = [[["Alex", "4", "4"], "Alex"], [["Lee", "3", "4"], "Waitlist"]]
        row = isolate.evaluate(source, cases)
        self.assertTrue(row["inline_tests"] and row["compiled"])
        self.assertEqual(row["native"], row["wasi"])
        self.assertEqual(row["passed"], 2)
        self.assertEqual(row["functions"][0]["name"], "admit")
        broken = source.replace("group <= seats", "group < seats")
        failed = isolate.evaluate(broken, cases)
        self.assertFalse(failed["inline_tests"])
        self.assertEqual(failed["passed"], 1)

    def test_failed_build_and_suggestion_are_separate(self):
        broken = "fn main() { let mut total = 5; total += 1; print(total) }"
        row = isolate.evaluate(broken, [[[], "6"]])
        self.assertFalse(row["compiled"])
        self.assertEqual(row["native"], [])
        self.assertEqual(isolate.suggest(broken)[0]["replace"], "= total +")


if __name__ == "__main__":
    unittest.main()
