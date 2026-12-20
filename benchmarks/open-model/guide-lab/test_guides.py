"""Check prompt generation and guide matching without a compiler or model."""

import hashlib
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


HERE = Path(__file__).resolve().parent


def generate(*args, stdin=b""):
    with tempfile.TemporaryDirectory() as folder:
        result = subprocess.run(
            [sys.executable, "-I", HERE / "generate.py", *args],
            cwd=folder, input=stdin, capture_output=True, timeout=10,
        )
        if list(Path(folder).iterdir()):
            raise AssertionError("Generator wrote files in the working directory")
        return result


class PromptTests(unittest.TestCase):
    def test_matched_messages(self):
        task = 'Print the shelf label.\nKeep "Café " exactly.\n'
        result = generate("--task", task)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, generate(stdin=task.encode()).stdout)
        pair = json.loads(result.stdout)
        self.assertEqual(list(pair), ["direct", "typescript"])
        user = pair["direct"]["messages"][1]
        self.assertEqual(user["role"], "user")
        self.assertTrue(user["content"].endswith(task))
        for name, item in pair.items():
            text = (HERE / f"{name}.md").read_text(encoding="utf-8")
            self.assertEqual(item["messages"], [{"role": "system", "content": text}, user])
            self.assertEqual(item["guide_bytes"], len(text.encode()))
            self.assertEqual(item["guide_sha256"], hashlib.sha256(text.encode()).hexdigest())

    def test_empty_request(self):
        for value in (b"", b" \n"):
            result = generate(stdin=value)
            self.assertEqual(result.returncode, 2)
            self.assertEqual(result.stdout, b"")

    def test_lost_loan_test_stops_even_when_guides_match(self):
        with tempfile.TemporaryDirectory() as folder:
            shutil.copy(HERE / "verify.py", folder)
            for file in ("direct.md", "typescript.md"):
                text = (HERE / file).read_text(encoding="utf-8")
                changed = text.replace("test(days(2) === 14);\n", "")
                self.assertNotEqual(changed, text)
                (Path(folder) / file).write_text(changed, encoding="utf-8")
            result = subprocess.run(
                [sys.executable, "-I", "verify.py", "--blasto", "missing"],
                cwd=folder, capture_output=True, timeout=10,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b"test(days(2) === 14);", result.stderr)

    def test_loan_example_requires_one_passing_test(self):
        verifier = runpy.run_path(str(HERE / "verify.py"))
        _, programs = verifier["examples"]("direct")
        loan = programs[2]
        for status, report in [
            (1, {"code": "no_tests"}),
            (0, {"ok": True, "tests": 0, "failures": []}),
            (0, {"ok": True, "tests": 2, "failures": []}),
            (0, {"ok": False, "tests": 1, "failures": [{}]}),
        ]:
            with self.subTest(report=report), patch.object(subprocess, "run") as run:
                run.side_effect = [
                    subprocess.CompletedProcess([], 0, b""),
                    subprocess.CompletedProcess([], status, json.dumps(report).encode(), b""),
                ]
                with self.assertRaises(SystemExit):
                    verifier["verify"]("blasto", *loan)

    def test_typescript_comparisons_are_only_checked_statically(self):
        verifier = runpy.run_path(str(HERE / "verify.py"))
        with patch.object(subprocess, "run") as run, patch("builtins.print"):
            verifier["check_typescript"]("local-tsc")
        run.assert_called_once()
        command = run.call_args.args[0]
        self.assertEqual(command[0], "local-tsc")
        self.assertIn("--noEmit", command)
        self.assertIn("--strict", command)
        self.assertEqual(sum(str(arg).endswith(".ts") for arg in command), 4)
        self.assertTrue(run.call_args.kwargs["check"])

    def test_drift_stops_before_compiling(self):
        text = (HERE / "typescript.md").read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as folder:
            for file in ("verify.py", "direct.md"):
                shutil.copy(HERE / file, folder)
            for fragment in ("Write only Blasto", "[0]", "days(weeks: u32): u32", "On loan\n"):
                with self.subTest(fragment=fragment):
                    changed = text.replace(fragment, "x" + fragment, 1)
                    self.assertNotEqual(changed, text)
                    (Path(folder) / "typescript.md").write_text(changed, encoding="utf-8")
                    result = subprocess.run(
                        [sys.executable, "-I", "verify.py", "--blasto", "missing"],
                        cwd=folder, capture_output=True, timeout=10,
                    )
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn(b"guides must match", result.stderr)


if __name__ == "__main__":
    unittest.main()
