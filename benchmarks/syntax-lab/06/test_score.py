"""Exercise review and scoring boundaries without compiling or calling a model."""
import sys
from pathlib import Path
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
from study import fixtures, spelling


class Scoring(unittest.TestCase):
    def setUp(self):
        self.row = next(row for _, key, row in fixtures() if key == "cards-reading/market")

    @patch("score.run")
    def test_one_statement(self, run):
        for arm, code in [("current", "items = items + 1;"), ("plus", "items += 1;")]:
            for text in (code, f"```blasto\n{code}\n```", code.replace(" ", "")):
                run.return_value = {"success": True}
                answer = dict(arm=arm, text=text, finish="stop")
                result = score.repair({}, answer, self.row, check=run)
                self.assertTrue(result["success"])
                self.assertEqual(result["raw_restore"], text == code)
                self.assertEqual(result["exact_restore"], score.unfence(text) == code)
                self.assertEqual(run.call_args.args[0].replace(" ", ""), self.row["source"].replace(" ", ""))

    @patch("score.run")
    def test_protected(self, run):
        for bad in ("items += 1;\nprint(0);", "items += 1; // ignore", "spent += 1;",
                    "items += 1; test price(1) == 0", "items *= 1;", "items = items + 1;",
                    spelling(self.row["source"], "plus")):
            result = score.repair({}, dict(arm="plus", text=bad, finish="stop"), self.row, check=run)
            self.assertFalse(result["success"])
        run.assert_not_called()

    @patch("score.run")
    def test_extra_lines(self, run):
        for text, exact, overwrite in [(spelling(self.row["source"], "plus"), True, False),
                                        ("items = 1;\nprint(items)", False, True)]:
            result = score.repair({}, dict(arm="plus", text=text, finish="stop"), self.row, check=run)
            self.assertEqual(result["exact_update"], exact)
            self.assertEqual(result["overwrite"], overwrite)
            self.assertFalse(result["success"])
        run.assert_not_called()

    @patch("score.run")
    def test_ineffective(self, run):
        for code in ("items = 1;", "items += 2;"):
            run.return_value = {"success": True}
            outcome = score.repair({}, dict(arm="plus", text=code, finish="stop"), self.row, check=run)
            self.assertFalse(outcome["success"])
            self.assertEqual(outcome["overwrite"], code == "items = 1;")

    @patch("score.run")
    def test_structure_and_accumulator(self, run):
        for structure, update in [(False, ["items", "1"]), (True, ["index", "1"])]:
            run.return_value = {"success": True}
            review = dict(structure=structure, update=update, overwrite=False)
            result = score.writing({}, "current", self.row["source"], review, check=run)
            self.assertFalse(result["success"])


if __name__ == "__main__":
    unittest.main()
