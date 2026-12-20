"""Check the extra repair cases without compiling or running any program."""
import json
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import more_repairs


class MoreRepairs(unittest.TestCase):
    def test_new_inputs_only(self):
        for size in ("small", "medium", "large"):
            with self.subTest(size=size):
                task = json.loads((HERE / "fixtures" / f"{size}.json").read_bytes())
                old = {tuple(args) for args, _ in task["cases"]}
                old.add(tuple(task["read_args"]))
                cases = more_repairs.repair(size)
                self.assertEqual(len(cases), 8)
                self.assertEqual(len({tuple(args) for args, _ in cases}), 8)
                for args, expected in cases:
                    self.assertNotIn(tuple(args), old)
                    self.assertEqual(len(args), len(task["read_args"]))
                    self.assertTrue(all(isinstance(arg, str) for arg in args))
                    self.assertTrue(expected and not expected.endswith("\n"))

    def test_playbill_boundary(self):
        results = {minutes: out for (_, minutes), out in more_repairs.repair("small")}
        self.assertEqual(results["89"], "Fog (89 min)\nNo break")
        self.assertEqual(results["90"], "Café Noir (90 min)\nWith a break")
        self.assertEqual(results["91"], "Seaside (91 min)\nWith a break")

    def test_episode_pauses(self):
        results = {tuple(args): out for args, out in more_repairs.repair("medium")}
        self.assertEqual(results["0", "10", "4"], "Silence 0 s\nEpisode 0 s")
        self.assertEqual(results["1", "1", "9"], "Silence 0 s\nEpisode 1 s")
        self.assertEqual(results["2", "0", "4"], "Silence 4 s\nEpisode 4 s")
        self.assertEqual(results["12", "60", "5"], "Silence 55 s\nEpisode 775 s")

    def test_transfer_gate_and_margin(self):
        results = {tuple(args): out for args, out in more_repairs.repair("large")}
        self.assertEqual(results["12", "12", "0", "true"],
                         "Platform 12 to 12\nStay here\nAllow 3 min\nShort 3 min")
        self.assertEqual(results["12", "7", "16", "true"],
                         "Platform 12 to 7\nLower numbers\nAllow 16 min\nJust enough time")
        self.assertEqual(results["2", "4", "7", "false"],
                         "Platform 2 to 4\nHigher numbers\nAllow 8 min\nShort 1 min")
        self.assertEqual(results["6", "2", "15", "true"],
                         "Platform 6 to 2\nLower numbers\nAllow 14 min\nSpare 1 min")
        self.assertEqual(results["12", "0", "30", "true"], "Check the platform")

    def test_unknown_size(self):
        with self.assertRaises(ValueError):
            more_repairs.repair("tiny")
        with self.assertRaises(ValueError):
            more_repairs.sample("tiny", 1)

    def test_seed_must_be_an_integer_in_range(self):
        for seed in (0, -1, 1000000, True, 1.0, "2", None):
            with self.subTest(seed=seed), self.assertRaises(ValueError):
                more_repairs.sample("small", seed)

    def test_seeded_batches(self):
        for size in ("small", "medium", "large"):
            task = json.loads((HERE / "fixtures" / f"{size}.json").read_bytes())
            fixed = task["cases"] + more_repairs.repair(size)
            old = {tuple(args) for args, _ in fixed}
            old.add(tuple(task["read_args"]))
            self.assertNotEqual(more_repairs.sample(size, 1), more_repairs.sample(size, 999999))
            for seed in (*range(1, 51), 999999):
                with self.subTest(size=size, seed=seed):
                    cases = more_repairs.sample(size, seed)
                    self.assertEqual(cases, more_repairs.sample(size, seed))
                    inputs = {tuple(args) for args, _ in cases}
                    self.assertEqual((len(cases), len(inputs)), (8, 8))
                    self.assertTrue(inputs.isdisjoint(old))
                    for args, out in cases:
                        self.assertTrue(all(isinstance(arg, str) for arg in args))
                        self.assertTrue(out and not out.endswith("\n"))
                    self.check_trigger(size, cases)

    def check_trigger(self, size, cases):
        if size == "small":
            self.assertTrue(all(0 <= int(args[1]) <= 180 for args, _ in cases))
            self.assertTrue(any(minutes == "90" and out.endswith("With a break")
                                for (_, minutes), out in cases))
        elif size == "medium":
            for args, _ in cases:
                count, seconds, pause = map(int, args)
                self.assertTrue(0 <= count <= 16 and 1 <= seconds <= 120 and 0 <= pause <= 12)
            self.assertTrue(any(int(n) > 1 and int(p) > 0 and
                                out.startswith(f"Silence {(int(n) - 1) * int(p)} s\n")
                                for (n, _, p), out in cases))
        else:
            for (a, b, wait, bag), _ in cases:
                self.assertTrue(1 <= int(a) <= 12 and 1 <= int(b) <= 12 and 0 <= int(wait) <= 27)
                self.assertIn(bag, ("true", "false"))
            self.assertTrue(any(a != b and
                                f"Allow {2 * abs(int(a) - int(b)) + (6 if bag == 'true' else 4)} min" in out
                                for (a, b, _, bag), out in cases))


if __name__ == "__main__":
    unittest.main()
