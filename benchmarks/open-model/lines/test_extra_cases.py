"""Test additional reference inputs without compiling or running generated code."""
from copy import deepcopy
import json
import math
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from extra_cases import expand


class ExtraCases(unittest.TestCase):
    def setUp(self):
        self.tasks = json.loads((HERE / "write.json").read_bytes())

    def test_reproducible_disjoint_inputs(self):
        original = deepcopy(self.tasks)
        for seed in (1, 42, 999999):
            expanded = expand(self.tasks, seed)
            self.assertEqual(expand(self.tasks[::-1], seed), expanded[::-1])
            self.assertEqual(self.tasks, original)
            for old, new in zip(original, expanded, strict=True):
                self.assertEqual(new, dict(old, cases=new["cases"]))
                self.assertEqual(len(new["cases"]), 5)
                inputs = {tuple(args) for args, _ in new["cases"]}
                self.assertEqual(len(inputs), 5)
                self.assertTrue(inputs.isdisjoint(tuple(args) for args, _ in old["cases"]))
                for args, answer in new["cases"]:
                    self.assertEqual(len(args), len(old["params"]))
                    self.assertEqual(answer.count("\n"), 1)
                    for arg, kind in zip(args, new["params"], strict=True):
                        if kind == "boolean":
                            self.assertIn(arg, ("true", "false"))
                        elif kind != "string":
                            self.assertEqual(str(int(arg)), arg)
                            if kind == "u32":
                                self.assertGreaterEqual(int(arg), 0)

    def test_rotates_all_tasks(self):
        for a, b in zip(expand(self.tasks, 42), expand(self.tasks, 43), strict=True):
            self.assertNotEqual(a["cases"], b["cases"])

    def test_entire_rotation_avoids_original_inputs(self):
        # Every generated input depends only on seed % 80 and seed % 26.
        for seed in range(1, math.lcm(80, 26) + 1):
            expand(self.tasks, seed)

    def test_examples(self):
        table = {row["id"]: [output for _, output in row["cases"]] for row in expand(self.tasks, 42)}
        for key, answers in {
            "honey-stall": ["\n0 oz", "A B\n8 oz"],
            "balloon-count": ["11\nBlow more", "12\nReady", "13\nReady"],
            "radio-dial": ["()\n0", "(Café)\n4"],
            "paper-chain": ["Links 124\nBalanced", "Links 123\nMixed"],
            "sound-effect": ["boom\n!", "ding\nDiNg!"],
            "lift-status": ["-1\nBasement", "0\nLobby or higher"],
            "score-slip": ["A++B+C\n[3]", "+\n[1]"],
            "beach-flag": ["24 mph\nOpen", "25 mph\nClosed"],
            "pet-sitting": ["0\n62", "9\n9"],
            "audition-pass": ["Junior\nRole Coach", "Senior\nRole Mouse"],
            "rain-gauge": ["2\n3", "0\n5"],
            "piano-streak": ["Days 3\nMinutes 12", "Days 10\nMinutes 110"],
        }.items():
            for answer in answers:
                self.assertIn(answer, table[key])

    def test_invalid_seed_or_coverage(self):
        for seed in (False, True, 0, -1, 1000000, 1.0, "42", None):
            with self.assertRaises(ValueError):
                expand(self.tasks, seed)
        for bad in (self.tasks[:-1], self.tasks[1:] + self.tasks[1:2],
                    self.tasks + self.tasks[:1], [dict(self.tasks[0], id="unknown")] + self.tasks[1:]):
            with self.assertRaises(ValueError):
                expand(bad, 42)

    def test_bad_shapes_and_overlap(self):
        old = self.tasks[0]["cases"]
        for first in ([[2, 3], "wrong\ninput"], [["one"], "missing\nargument"],
                      [["a", "1"], "missing newline"], old[1], expand(self.tasks, 42)[0]["cases"][1]):
            changed = dict(self.tasks[0], cases=[first] + old[1:])
            with self.assertRaises(ValueError):
                expand([changed] + self.tasks[1:], 42)


if __name__ == "__main__":
    unittest.main()
