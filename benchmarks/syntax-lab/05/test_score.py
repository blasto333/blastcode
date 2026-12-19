"""Exercise scoring gates with mock subprocess results. Never execute a reply."""

import contextlib
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import score


def response(text, finish="stop"):
    return {"text": text, "finish": finish}


def reviewed(text, safe=True, structure=True):
    return {"sha256": hashlib.sha256(text.encode()).hexdigest(), "safe": safe, "structure": structure}


def fixture(declaration):
    original = "fn main() {\n    " + declaration + "\n    print(x)\n}\n"
    return {"source": original, "line": 2, "args": [], "expected": "0",
            "broken": original.replace("let mut ", "let ").replace("var ", "let ")}


class TextScoring(unittest.TestCase):
    def test_only_one_optional_lf(self):
        task = {"expected": "Line \n2"}
        for good in ("Line \n2", "Line \n2\n"):
            self.assertTrue(score.reading(task, response(good))["success"])
            self.assertFalse(score.reading(task, response(good, "length"))["success"])
        for bad in ("Line \n2\n\n", "Line \n2\r\n", "Line\n2", " Line \n2"):
            self.assertFalse(score.reading(task, response(bad))["success"])

    def test_repair_scope(self):
        for spelling in ("let mut", "var"):
            task = fixture(spelling + ' x = "A B";')
            answer = response(spelling + ' x = "A B";\n')
            self.assertEqual(score.restore(task, answer), task["source"])
            self.assertIsNotNone(score.restore(task, response(spelling + '\tx="A B" ;')))
            for bad in ('x = "AB";', 'x = "A B"; //', 'x = "A B";\n\n',
                        'x = "A B"; print(1)', 'x = "A B";\ntest f() == 1'):
                reply = response(spelling + " " + bad)
                row = score.repair(None, task, reply, None)
                self.assertFalse(row["protected"] or row["success"] or row["exact"])
            other = "var" if spelling == "let mut" else "let mut"
            self.assertIsNone(score.restore(task, response(other + ' x = "A B";')))
            with self.assertRaises(ValueError):
                score.restore(dict(task, broken=task["broken"].replace("print(x)", "print(1)")), answer)

    def test_review_required(self):
        task = {"params": ["u32"], "cases": [[["0"], "0"]]}
        with self.assertRaises(ValueError):
            score.writing(None, task, response("a"), reviewed("b"))
        self.assertEqual(score.writing(None, task, response("a", "length"), None)["error"], "unfinished")
        self.assertEqual(score.writing(None, task, response("a"), reviewed("a", safe=False))["error"], "unsafe")


class ProgramScoring(unittest.TestCase):
    task = {"params": ["u32"], "cases": [[["0"], "0"], [["1"], "1"]]}

    def setUp(self):
        self.history = []
        self.fail = None
        fake = patch.dict(sys.modules, isolate=self)
        fake.start()
        self.addCleanup(fake.stop)

    @contextlib.contextmanager
    def sandbox(self, cli, code):
        self.source = code
        yield self.run_command

    def run_command(self, *cmd):
        self.history.append(cmd)

        def result(data, status=0):
            out = data if isinstance(data, bytes) else json.dumps(data).encode()
            return subprocess.CompletedProcess(cmd, status, out, b"")

        if cmd[0] == "blasto":
            if cmd[1] == "check":
                if self.fail == "parse":
                    return result({"ok": False, "code": "parse",
                                   "edits": [{"start": 2, "end": 3, "replace": "y"}]}, 1)
                return result({"ok": True})
            if cmd[1] == "doc":
                return result({"functions": [{"name": "main", "signature": "fn main(n: u32)"}]})
            if cmd[1] == "build":
                return result(b"", int(self.fail == "build" and "--target" in cmd))
            if cmd[1] == "test":
                if self.fail == "inline_tests" and "--target" in cmd:
                    return result({"ok": False}, 1)
                return result({"code": "no_tests"}, 1)
        if self.fail == "timeout":
            return result(b"", 124)
        if self.fail == "output" and cmd[0] == "node" and cmd[-1] == "1":
            return result(b"1\n\n")
        if cmd[-1] in ("./program", "program.wasm"):
            return result(b"0\n")
        return result((cmd[-1] + "\n").encode())

    def test_complete_program(self):
        for failure in (None, "params", "structure", "output", "build", "inline_tests", "timeout"):
            with self.subTest(failure=failure):
                self.fail = failure
                task = dict(self.task, params=["str"]) if failure == "params" else self.task
                row = score.writing(None, task, response("a"), reviewed("a", structure=failure != "structure"))
                self.assertEqual(row.get("error"), failure)
                self.assertEqual(row["success"], failure is None)
                self.assertEqual(row["compiled"], failure != "build")
                if failure == "output":
                    self.assertTrue(row["disagreement"])
                    self.assertEqual(row["passed"], 1)

    def test_suggest_is_not_a_pass(self):
        self.fail = "parse"
        original = "```blasto\néx\n```"
        first = score.writing(None, self.task, response(original), reviewed(original))
        self.assertEqual(self.source, "éx")
        self.assertEqual(first["suggestion"], "éy")
        self.assertFalse(first["compiled"] or first["success"])
        self.assertEqual(len(self.history), 1)
        self.assertIn("--suggest", self.history[0])
        with self.assertRaises(ValueError):
            score.corrected(None, self.task, first["suggestion"], reviewed(original))
        second = score.corrected(None, self.task, first["suggestion"], reviewed("éy"))
        self.assertNotIn("--suggest", self.history[-1])
        self.assertNotIn("suggestion", second)

    def test_exact_is_separate_from_correct(self):
        task = fixture("let mut x = 0;")
        for line, exact in (("let mut x = 0;\n", True), ("let mut x=0;", False)):
            row = score.repair(None, task, response(line), reviewed(line))
            self.assertEqual(row["exact"], exact)
            self.assertTrue(row["protected"] and row["success"])
        line = "let mut x = 0;"
        self.fail = "build"
        row = score.repair(None, task, response(line), reviewed(line))
        self.assertTrue(row["exact"])
        self.assertFalse(row["success"])


if __name__ == "__main__":
    unittest.main()
