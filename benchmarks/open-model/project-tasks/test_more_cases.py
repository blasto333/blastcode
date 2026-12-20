"""Check extra build cases without compiling any Blasto code."""

import json
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import more_cases


class MoreCasesTest(unittest.TestCase):
    def check_batch(self, size, lines, task, cases, previous):
        seen = {tuple(args) for args, _ in previous}
        self.assertEqual(len(cases), 8)
        for args, output in cases:
            self.assertNotIn(tuple(args), seen)
            seen.add(tuple(args))
            self.assertEqual(len(args), len(task["params"]))
            for arg, param in zip(args, task["params"]):
                self.assertIsInstance(arg, str)
                if param == "u32":
                    self.assertTrue(arg.isdecimal())
                    self.assertLessEqual(int(arg), 100)
                elif param == "boolean":
                    self.assertIn(arg, ("true", "false"))
                else:
                    self.assertEqual(param, "string")
                    self.assertEqual(arg.splitlines(), [arg])
            if size == "medium":
                self.assertLessEqual(int(args[-1]), 8)
            self.assertEqual(len(output.splitlines()), lines)
            self.assertFalse(output.endswith("\n"))

    def test_new_inputs_and_format(self):
        for size, lines in (("small", 2), ("medium", 4), ("large", 8)):
            with self.subTest(size=size):
                path = HERE / "build" / f"{size}.json"
                task = json.loads(path.read_text(encoding="utf-8"))
                extra = more_cases.build(size)
                self.check_batch(size, lines, task, extra, task["cases"])
                self.assertEqual(extra, more_cases.build(size))

    def test_samples_are_distinct_bounded_and_reproducible(self):
        for size, lines in (("small", 2), ("medium", 4), ("large", 8)):
            path = HERE / "build" / f"{size}.json"
            task = json.loads(path.read_text(encoding="utf-8"))
            fixed = task["cases"] + more_cases.build(size)
            self.assertNotEqual(more_cases.sample(size, 1), more_cases.sample(size, 2))
            for seed in (*range(1, 101), 999999):
                with self.subTest(size=size, seed=seed):
                    cases = more_cases.sample(size, seed)
                    self.assertEqual(cases, more_cases.sample(size, seed))
                    self.check_batch(size, lines, task, cases, fixed)
                    if size != "large":
                        names = {args[0] for args, _ in cases}
                        self.assertEqual(len(names), 8)
                        self.assertTrue(names.isdisjoint(args[0] for args, _ in fixed))

    def test_sample_outcomes(self):
        for size, required in (
            ("small", {"Stay inside", "Pack a coat", "Go walking"}),
            ("medium", {"Group Makeup", "Group Review", "Group Standard", "Group Advanced"}),
            ("large", {"Top Cards", "Top Mugs", "Top Bags"}),
        ):
            with self.subTest(size=size):
                outcomes = {out.splitlines()[-1] for _, out in more_cases.sample(size, 42)}
                self.assertEqual(outcomes, required)

    def test_invalid_seeds(self):
        for seed in (-1, 0, 1000000, True, 1.0, "1", None):
            with self.subTest(seed=seed), self.assertRaises(ValueError):
                more_cases.sample("small", seed)

    def test_weather_cutoffs_and_town_spelling(self):
        weather = {tuple(args): out for args, out in more_cases.build("small")}
        self.assertEqual(weather["São José", "0", "60"], "São José\nPack a coat")
        self.assertEqual(weather["North  Bend", "39", "0"], "North  Bend\nGo walking")
        self.assertEqual(weather["St. Ives", "40", "61"], "St. Ives\nStay inside")

    def test_attendance_precedence_and_mean_rounding(self):
        groups = {tuple(args): out for args, out in more_cases.build("medium")}
        self.assertEqual(groups["Ana María", "99", "39", "100", "5"],
                         "Ana María\nMean 79\nLowest 39\nGroup Makeup")
        self.assertEqual(groups["Ana María", "99", "39", "100", "6"],
                         "Ana María\nMean 79\nLowest 39\nGroup Review")
        self.assertEqual(groups["Kim", "80", "79", "80", "6"],
                         "Kim\nMean 79\nLowest 79\nGroup Standard")
        self.assertEqual(groups["Jae", "100", "100", "40", "7"],
                         "Jae\nMean 80\nLowest 40\nGroup Advanced")

    def test_discount_cutoff_stock_and_ties(self):
        orders = {tuple(args): out for args, out in more_cases.build("large")}
        self.assertIn("Discount 0\nDue 27", orders["7", "1", "0", "true"])
        self.assertIn("Discount 3\nDue 27", orders["8", "1", "0", "true"])
        self.assertIn("Discount 0\nDue 30", orders["8", "1", "0", "false"])
        self.assertEqual(orders["9", "7", "0", "true"],
                         "Cards 8 1 24\nMugs 5 2 30\nBags 0 0 0\nItems 13\n"
                         "Missing 3\nDiscount 5\nDue 49\nTop Mugs")
        self.assertTrue(orders["6", "0", "2", "true"].endswith("Top Cards"))
        self.assertTrue(orders["0", "0", "0", "false"].endswith("Top None"))

    def test_invalid_size(self):
        with self.assertRaises(ValueError):
            more_cases.build("unknown")
        with self.assertRaises(ValueError):
            more_cases.sample("unknown", 1)


if __name__ == "__main__":
    unittest.main()
