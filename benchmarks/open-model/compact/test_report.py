"""Audit saved observations and deliberately inconsistent copies, entirely offline."""
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import report


class Report(unittest.TestCase):
    def setUp(self):
        self.records = report.load(HERE / "records.jsonl")
        self.runs = report.load(HERE / "runs.jsonl")
        self.run = next(r for r in self.runs if r["first"]["passed"] == 5 and
                        all(r["first"][k] for k in ("tests", "params", "names")))
        self.reply = next(row for row in self.records
                          if all(row[k] == self.run[k] for k in ("model", "arm", "id")))
        task = next(t for t in report.infer.tasks("write") if t["id"] == self.run["id"])
        self.expected = [want for _, want in task["cases"]]

    def test_saved_report(self):
        self.assertEqual(report.audit(), json.loads((HERE / "results.json").read_bytes()))

    def test_reading_preserves_spacing(self):
        expected = "one\ntwo"
        for suffix in ("", "\n"):
            self.assertTrue(report.exact(expected + suffix, expected))
        for text in (" one\ntwo", "one\ntwo ", "one\r\ntwo", "one\ntwo\n\n", "```\none\ntwo\n```"):
            self.assertFalse(report.exact(text, expected))

    def test_missing_or_duplicate_observations(self):
        for replies, runs, message in [
            (self.records[:-1], self.runs, "missing or unexpected reply"),
            (self.records, self.runs[:-1], "replay coverage"),
            (self.records + self.records[:1], self.runs, "duplicate observation"),
            (self.records, self.runs + self.runs[:1], "duplicate observation"),
        ]:
            with self.subTest(message=message), self.assertRaisesRegex(ValueError, message):
                report.summarize(replies, runs)

    def test_stale_or_truncated_reply(self):
        with self.assertRaisesRegex(ValueError, "response digest"):
            report.validate(dict(self.reply, text=self.reply["text"] + " "), self.run, self.expected)
        with self.assertRaisesRegex(ValueError, "finish"):
            report.validate(dict(self.reply, finish="length"), self.run, self.expected)

    def test_disagreement_and_partial_results(self):
        first = self.run["first"]
        first["wasi"][0][1] += "\n"
        first["passed"] -= 1
        with self.assertRaisesRegex(ValueError, "case score"):
            report.check_status(first, self.expected)
        first["disagreement"] = True
        self.assertFalse(report.check_status(first, self.expected))
        first["native"].pop()
        with self.assertRaisesRegex(ValueError, "target results"):
            report.check_status(first, self.expected)

    def test_no_edit_after_success(self):
        self.assertEqual(report.validate(self.reply, self.run, self.expected), (True, True))
        self.run["after"] = dict(self.run["first"], code=self.reply["text"])
        with self.assertRaisesRegex(ValueError, "unexpected edit"):
            report.validate(self.reply, self.run, self.expected)

    def test_reference_and_reviewed_edit_must_match(self):
        load = report.load
        for file, field, message in [("controls.jsonl", "sha256", "reference"),
                                     ("edits.jsonl", "code", "edited copies")]:
            def changed(path):
                rows = load(path)
                if path.name == file:
                    rows[0][field] += " "
                return rows

            with patch.object(report, "load", changed), self.assertRaisesRegex(ValueError, message):
                report.audit()


if __name__ == "__main__":
    unittest.main()
