"""Exercise the Actions summary with synthetic observations only."""
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import metrics

PRIVATE = "private\n## forged | <img>"


def row(arm, repeat=1, **fields):
    data = dict(model=PRIVATE, arm=arm, skill="read", id=PRIVATE, repeat=repeat,
                prompt_tokens=30, completion_tokens=10, elapsed_ms=100, finish="stop", text=PRIVATE)
    if fields.get("skill") != "write":
        data["correct"] = False
    return {**data, **fields}


def result(**fields):
    return dict(dict(compiled=True, params=True, names=True, tests=True, passed=5,
                     native=PRIVATE, code=PRIVATE), **fields)


class Metrics(unittest.TestCase):
    def test_read_pairs_and_private_fields(self):
        rows = [row("compact", 1, correct=True), row("public", 2, correct=True),
                row("public", 1), row("compact", 2, correct=True, finish="length"),
                row("compact", 3, correct=True), row("examples", 1, model="other")]
        summary = metrics.summarize(rows)
        compact = summary["read"]["compact"]
        self.assertEqual(compact["exact"], 2)
        self.assertEqual(compact["vs_public"], dict(gained=1, lost=1, paired=2))
        self.assertNotIn("vs_public", summary["read"]["examples"])
        self.assertNotIn("private", json.dumps(summary) + metrics.markdown(summary))

    def test_pending_and_zero_time(self):
        rows = [row("header", skill="write", finish="blocked", elapsed_ms=0)]
        summary = metrics.summarize(rows)
        self.assertIsNone(summary["total"]["tokens_per_second"])
        self.assertEqual(summary["total"]["blocked"], 1)
        self.assertEqual(summary["total"]["unfinished"], 1)
        self.assertNotIn("first", summary["write"]["header"])
        self.assertIn("pending", metrics.markdown(summary))
        with self.assertRaises(ValueError):
            metrics.summarize(rows, [])

    def test_request_times_and_weighted_rate(self):
        rows = [row("public", i, elapsed_ms=i * 100) for i in range(1, 21)]
        total = metrics.summarize(rows)["total"]
        self.assertEqual(total["median_ms"], 1050)
        self.assertEqual(total["p95_ms"], 1900)
        self.assertEqual(total["elapsed_ms"], 21000)
        self.assertEqual(total["tokens_per_second"], round(200 / 21, 2))
        self.assertEqual(total["total_tokens"], 800)

    def test_edits_and_checks(self):
        rows = [row(arm, i, skill="write") for arm in ("header", "public") for i in (1, 2, 3)]
        rejected = result(compiled=False, params=False, names=False, tests=False, passed=0)
        runs = [dict(r, first=result(), after=None) for r in rows]
        runs[0].update(first=rejected, after=result())
        runs[1].update(first=rejected, after=result(tests=False))
        runs[2].update(first=result(names=False, passed=4))
        runs[3].update(first=result(params=False))
        summary = metrics.summarize(rows, runs[::-1])
        header = summary["write"]["header"]
        self.assertEqual((header["edits"], header["fixed"]), (2, 1))
        self.assertEqual(header["first"]["checks"], 0)
        self.assertEqual(header["after"], dict(built=3, types=3, names=2, passed_cases=14,
                                               total_cases=15, behavior=2, checks=1,
                                               vs_public=dict(gained=1, lost=2, paired=3)))
        self.assertNotIn("private", json.dumps(summary) + metrics.markdown(summary))
        with self.assertRaises(ValueError):
            metrics.summarize(rows, runs + runs[:1])

    def test_invalid_groups_and_repeats(self):
        for rows in ([row(PRIVATE)], [row("header")], [row("public", 0)], [row("public")] * 2):
            with self.assertRaises(ValueError):
                metrics.summarize(rows)


if __name__ == "__main__":
    unittest.main()
