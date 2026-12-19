"""Offline data checks. No model, compiler or generated program runs here."""
import json
from pathlib import Path
from runpy import run_path
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
report = run_path(str(HERE / "report.py"))
exp = report["exp"]


class Study(unittest.TestCase):
    def test_saved_evidence(self):
        for confirm in (False, True):
            folder = HERE / "confirm" if confirm else HERE
            saved = json.loads((folder / "results.json").read_bytes())
            self.assertEqual(report["audit"](confirm), saved)
        run_path(str(HERE / "validate.py"))["validate"]()

    def test_only_grammar_varies(self):
        for confirm in (False, True):
            for _, task in exp["tasks"](confirm):
                brief = task["task"]
                first, second, _ = brief.split(". ", 2)
                for model in exp["MODELS"]:
                    free = json.loads(exp["request"](model, brief, False))
                    fixed = json.loads(exp["request"](model, brief, True))
                    self.assertEqual(fixed.pop("grammar"), exp["grammar"](first + ". " + second + ". Other."))
                    self.assertEqual(fixed, free)
                    self.assertEqual(free["messages"][1]["content"], exp["PROMPT"] + brief)

    def test_unsupported_briefs(self):
        _, task = next(exp["tasks"](True))
        for brief in ("Choose any main. Anything. End.", task["task"].replace("needsride", "main"),
                      task["task"].replace("note: str", "note: str, note: str")):
            with self.assertRaises(ValueError):
                exp["headers"](brief)

    def test_archive_pin(self):
        with tempfile.TemporaryDirectory() as root:
            (Path(root) / "records.jsonl").write_bytes(b"")
            with self.assertRaises(ValueError):
                list(run_path(str(HERE / "collect.py"))["originals"](Path(root), "qwen"))

    def test_right_output_alone_is_insufficient(self):
        d = HERE / "confirm"
        answers, runs = [list(map(json.loads, (d / path).read_bytes().splitlines()))
                         for path in ("records.jsonl", "runs.jsonl")]
        tasks = dict(exp["tasks"](True))
        reviews = json.loads((d / "review.json").read_bytes())
        for item, result in zip(answers, runs):
            if item["model"] != "qwen" or item["pair"] != "b-b06":
                continue
            review = reviews["qwen/" + item["arm"] + "/b-b06"]
            args = tasks["b-b06"], item["answer"], result["run"], review
            actual = report["score"](*args)
            self.assertTrue(actual["all_outputs"])
            self.assertEqual(actual["complete"], item["arm"] == "free")
            if item["arm"] == "free":
                result["run"]["native"]["inline_pass"] = False
                self.assertFalse(report["score"](*args)["complete"])
                del result["run"]["native"]["inline_pass"]
                result["run"]["wasi"]["outputs"][0][1] += " "
                self.assertEqual(report["score"](*args)["both_cases"], 4)
                self.assertTrue(report["score"](*args)["disagreements"])
                self.assertFalse(report["score"](*args)["complete"])
                result["run"]["wasi"]["outputs"].pop()
                with self.assertRaises(ValueError):
                    report["score"](*args)


if __name__ == "__main__":
    unittest.main()
