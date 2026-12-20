"""Test the Markdown report with synthetic scores only."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import metrics


def attempt(**changes):
    ran = changes.get("compiled", True)
    return dict(model="tiny", size="small", skill="repair", mode="files", located=True,
                correct=True, compiled=True, elapsed_ms=100, context_ms=4, verify_ms=8,
                native_ms=1 if ran else None, wasi_ms=4 if ran else None,
                prompt_tokens=30, completion_tokens=10, finish="stop") | changes


def table(rows):
    return [line.strip("|").strip().split(" | ") for line in metrics.report(rows).splitlines()
            if line.startswith("| ")][1:]


class Metrics(unittest.TestCase):
    def test_denominators_and_skipped_checks(self):
        rows = [attempt(), attempt(correct=False, compiled=False),
                attempt(correct=False, compiled=None, verify_ms=0, finish="length"),
                attempt(located=False, correct=False, compiled=None, verify_ms=0, finish="selection")]
        self.assertEqual(table(rows), [["tiny", "small", "repair", "files", "3/4", "1/4",
                                        "1/2", "2/4", "4.0 / 4", "100.0 / 100", "4.0 / 8",
                                        "1 / 1", "4 / 4", "120", "40"]])

    def test_stable_groups_and_inapplicable_scores(self):
        rows = [attempt(model="other"), attempt(size="large"), attempt(size="medium"),
                attempt(skill="read", compiled=None, verify_ms=0, mode="cli"),
                attempt(skill="build", located=None, mode="none"),
                attempt(mode="cli"), attempt(mode="saved"), attempt(mode="files")]
        self.assertEqual(metrics.report(rows), metrics.report(rows[::-1]))
        data = table(rows)
        self.assertEqual([r[:4] for r in data], [
            ["other", "small", "repair", "files"], ["tiny", "small", "read", "cli"],
            ["tiny", "small", "build", "none"], ["tiny", "small", "repair", "files"],
            ["tiny", "small", "repair", "saved"], ["tiny", "small", "repair", "cli"],
            ["tiny", "medium", "repair", "files"], ["tiny", "large", "repair", "files"]])
        self.assertEqual(data[1][4:7], ["1/1", "1/1", "—"])
        self.assertEqual(data[1][11:13], ["—", "—"])
        self.assertEqual(data[2][4:7], ["—", "1/1", "1/1"])

    def test_nearest_rank_and_token_totals(self):
        rows = [attempt(elapsed_ms=10 * i, context_ms=i, verify_ms=5 * i, native_ms=i, wasi_ms=2 * i,
                        prompt_tokens=i, completion_tokens=i + 1) for i in range(20, 0, -1)]
        self.assertEqual(table(rows)[0][-7:], ["10.5 / 19", "105.0 / 190", "52.5 / 95",
                                              "10.5 / 19", "21.0 / 38", "210", "230"])

    def test_measured_zero_and_incorrect_runs_are_included(self):
        rows = [attempt(native_ms=0, wasi_ms=2, correct=False), attempt(),
                attempt(compiled=False, correct=False)]
        self.assertEqual(table(rows)[0][11:13], ["0.5 / 1", "3.0 / 4"])

    def test_model_stays_in_one_cell_and_private_fields_stay_out(self):
        rows = [attempt(model="tiny |\n## <img>", text="private", prompt="private", finish="private")]
        report = metrics.report(rows)
        self.assertNotIn("private", report)
        self.assertNotIn("<img>", report)
        self.assertNotIn("\n## <img>", report)
        self.assertEqual(len(table(rows)[0]), 15)

    def test_invalid_attempts(self):
        for rows in ([], [attempt(skill="other")], [attempt(mode="other")], [attempt(size="other")],
                     [attempt(located=None)], [attempt(correct=None)], [attempt(compiled=1)],
                     [attempt(native_ms=-1)], [attempt(wasi_ms=None)], [attempt(native_ms=False)],
                     [attempt(verify_ms=-1)], [attempt(prompt_tokens=False)]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                metrics.report(rows)


if __name__ == "__main__":
    unittest.main()
