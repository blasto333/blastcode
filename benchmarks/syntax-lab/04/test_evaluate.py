"""Offline scorer tests. Integration cases require the same sandbox as the study."""

import json
from pathlib import Path
from subprocess import CompletedProcess, TimeoutExpired
import unittest
from unittest.mock import patch

import evaluate
from spellings import translate


DATA = evaluate.ROOT / "benchmarks/open-model"


def task(suite, name):
    rows = json.loads((DATA / suite).read_bytes())
    return next(row for row in rows if row["id"] == name)


class Scoring(unittest.TestCase):
    @patch("isolation.run")
    def test_reject_before_compiler(self, run):
        row = task("text-writing.json", "payload")
        with self.assertRaises(ValueError):
            evaluate.score(row, row["source"], "short", reviewed=False)
        report = evaluate.score(row, row["source"], "long", reviewed=True, suggest=True)
        self.assertEqual(report["error"], "spelling")
        run.assert_not_called()

    @patch("isolation.run")
    def test_all_inputs_both_targets(self, run):
        def result(stdout):
            return CompletedProcess([], 0, stdout, b"")

        run.side_effect = [result(b"a\n"), result(b"b\n"), TimeoutExpired([], 1),
                           result(b"a\n"), result(b"b \n"), result(b"c\n")]
        report = {}
        evaluate._run_cases(Path("."), [([], c) for c in "abc"], report)
        self.assertEqual(report["passed"], 1)
        self.assertTrue(report["case_status_disagreement"])
        self.assertEqual(report["error"], "timeout")

    def test_suggestion_is_an_unscored_copy(self):
        row = task("text-writing.json", "payload")
        good = "// π\n" + translate(row["source"])
        broken = good.replace("text.bytes(message)", "message.bytes().count()")
        report = evaluate.score(row, broken, "long", reviewed=True, suggest=True)
        self.assertFalse(report["compiled"])
        self.assertFalse(report["complete"])
        self.assertEqual(report["suggestion"], good)

    def test_helper_must_contribute_to_main(self):
        row = task("cards-writing.json", "tiles")
        source = (DATA / "helper-audit/test-only.blasto").read_text()
        report = evaluate.score(row, source, "short", reviewed=True, requirements_ok=False)
        self.assertEqual(report["passed"], len(row["cases"]))
        self.assertTrue(report["inline_tests"])
        self.assertFalse(report["helper_reachable"])
        self.assertFalse(report["complete"])

    def test_dual_helper(self):
        row = task("fresh-writing-v2/tasks.json", "coinflip")
        report = evaluate.score(row, translate(row["source"]), "long",
                                reviewed=True, requirements_ok=True)
        self.assertTrue(report["complete"], report)

    def test_wrong_width_and_missing_purity(self):
        row = task("fresh-writing-v2/tasks.json", "donations")
        changed = row["source"].replace(" !pure", "").replace("u32", "u16")
        report = evaluate.score(row, changed, "short", reviewed=True, requirements_ok=True)
        self.assertEqual(report["passed"], len(row["cases"]))
        self.assertFalse(report["params_match"])
        self.assertFalse(report["helper_match"])
        self.assertFalse(report["complete"])

    def test_loop_requires_review(self):
        row = task("fresh-writing-v2/tasks.json", "freethrows")
        report = evaluate.score(row, row["source"], "short", reviewed=True)
        self.assertTrue(report["compiled"])
        self.assertEqual(report["passed"], len(row["cases"]))
        self.assertEqual(report["error"], "requirements_ok")
        self.assertFalse(report["complete"])


if __name__ == "__main__":
    unittest.main()
