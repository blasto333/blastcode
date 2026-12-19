"""Audit saved data and review boundaries without executing answers or calling a model."""
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import Mock, patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import audit
import check
import prepare
import trial

DATA = HERE / "evidence"


class Evidence(unittest.TestCase):
    def setUp(self):
        self.records, self.sources, self.edits, self.runs = [
            prepare.decode((DATA / ("qwen15." + label + ".jsonl")).read_bytes())
            for label in ("records", "sources", "edits", "runs")]

    def validate(self):
        audit.validate(self.records, self.sources, self.edits, self.runs, "qwen15")

    def test_snapshot(self):
        self.assertEqual(audit.audit(DATA), json.loads((HERE / "results.json").read_bytes()))
        self.assertEqual(len(self.runs), 120)

    def test_duplicate_or_missing_rows(self):
        self.records.append(self.records[0])
        with self.assertRaisesRegex(ValueError, "repeated request"):
            self.validate()
        self.records = self.records[1:-1]
        with self.assertRaisesRegex(ValueError, "missing"):
            self.validate()

    def test_wasi_failure_cannot_count_as_a_pass(self):
        good = next(r for r in self.runs if r["first"]["passed"] == 5)
        good["first"]["wasi"][0][0] = 1
        with self.assertRaisesRegex(ValueError, "case counts"):
            self.validate()

    def test_unreviewed_changes(self):
        self.edits[0]["code"] += " "
        with self.assertRaisesRegex(ValueError, "corrections"):
            self.validate()
        self.sources[0]["code"] += " "
        with self.assertRaisesRegex(ValueError, "Blasto answer"):
            self.validate()

    def test_digest_gate_before_execution(self):
        raw = prepare.encode(self.records)
        with patch.object(prepare, "prepare", return_value=self.sources) as parsed:
            with self.assertRaisesRegex(ValueError, "answers have changed"):
                check.approved_copies(raw, "0" * 64, "0" * 64)
            parsed.assert_not_called()
            with self.assertRaisesRegex(ValueError, "prepared source"):
                check.approved_copies(raw, trial.digest(raw), "0" * 64)

    def test_compiler_cannot_run_unreviewed_edit(self):
        row = dict(self.sources[0], code="a")
        replay = Mock()
        replay.run.return_value = {"error": "parse"}, [{"start": 0, "end": 1, "replace": "b"}]
        with self.assertRaisesRegex(ValueError, "suggestions"):
            check.score(replay, [], [row], False, None)
        replay.run.assert_called_once()
        self.assertEqual(replay.run.call_args.args[-1], "first")


if __name__ == "__main__":
    unittest.main()
