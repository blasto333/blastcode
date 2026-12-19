"""Check prompt generation and guide matching without a compiler or model."""

import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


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

    def test_drift_stops_before_compiling(self):
        text = (HERE / "typescript.md").read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as folder:
            for file in ("verify.py", "direct.md"):
                shutil.copy(HERE / file, folder)
            for fragment in ("Write only Blasto", "[0]", "weeks * 7\n", "On loan\n"):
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
