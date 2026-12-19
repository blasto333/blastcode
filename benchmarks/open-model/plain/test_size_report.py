"""Check reference sizing and offline score breakdowns."""
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import size_report as sizes


class SizeReport(unittest.TestCase):
    def test_nonblank_boundaries(self):
        for count, label in [(1, "1–4"), (4, "1–4"), (5, "5–11"), (11, "5–11"),
                             (12, "12–30"), (30, "12–30"), (31, "31+")]:
            self.assertEqual(sizes.band("}\r\n  \t\n" * count), label)
        with self.assertRaises(ValueError):
            sizes.band(" \n")

    def test_families_exclude_adapter_and_other_guides(self):
        def attempt(model, guide, first, after):
            return dict(model=model, arm=guide, id="a"), "write", first, after

        rows = [attempt("qwen05", "plain", False, True),
                attempt("qwen15", "plain", True, True),
                attempt("qwen15", "adapter", False, False),
                attempt("smol17", "plain", False, False),
                attempt("qwen15", "typed", True, True),
                attempt("qwen15", "cards", True, True)]
        scores = sizes.tally(rows, {("write", "a"): "12–30"})
        self.assertEqual(sizes.cell(scores["Qwen2.5-Coder", "All", "plain", "write", "12–30"]),
                         "1/2 → 2/2")
        self.assertEqual(sizes.cell(scores["Qwen2.5-Coder", "1.5B", "adapter", "write", "12–30"]),
                         "0/1 → 0/1")
        self.assertEqual(len(scores), 6)

    def test_audited_report_offline(self):
        out = StringIO()
        with patch.object(sizes.trial, "ask") as ask, patch.object(sizes.prepare, "lower") as lower:
            with redirect_stdout(out):
                sizes.report()
            ask.assert_not_called()
            lower.assert_not_called()
        markdown = out.getvalue()
        self.assertIn("| Qwen2.5-Coder | 1.5B | plain | 2/5 | 6/27 | 4/10 → 4/10 | 10/22 → 11/22 |",
                      markdown)
        self.assertIn("12–30 or 31+", markdown)
        self.assertNotIn("fn main", markdown)

    def test_stale_results(self):
        with patch.object(sizes.audit, "audit", return_value={}):
            with self.assertRaisesRegex(ValueError, "results.json"):
                sizes.report()


if __name__ == "__main__":
    unittest.main()
