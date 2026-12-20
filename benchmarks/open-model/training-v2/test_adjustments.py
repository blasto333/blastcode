"""Independent examples and bounds for each second step."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from adjustments import ADJUSTMENTS


class Adjustments(unittest.TestCase):
    def test_examples(self):
        inputs = ((0, 0), (0, 4), (7, 0), (7, 3), (2, 4), (6, 3))
        expected = {
            "add": (0, 4, 7, 10, 6, 9),
            "copies": (0, 0, 0, 21, 8, 18),
            "cap": (0, 0, 0, 3, 2, 3),
            "floor": (0, 4, 7, 7, 4, 6),
            "left": (0, 0, 7, 4, 0, 3),
            "gap": (0, 4, 7, 4, 2, 3),
            "share": (0, 0, 7, 1, 0, 1),
            "spare": (0, 0, 0, 3, 2, 2),
            "boxes": (0, 0, 0, 3, 1, 2),
            "double": (0, 0, 14, 11, 2, 9),
            "round": (0, 0, 7, 9, 4, 6),
            "mean": (0, 2, 3, 5, 3, 4),
            "pairs": (0, 0, 1, 10, 4, 9),
            "charge": (0, 0, 7, 10, 6, 9),
            "prize": (0, 8, 7, 10, 10, 12),
            "frame": (0, 8, 7, 13, 10, 12),
        }
        self.assertEqual(len(ADJUSTMENTS), 16)
        self.assertEqual({slug for slug, *_ in ADJUSTMENTS}, expected.keys())
        self.assertEqual(len(set(expected.values())), 16)
        for slug, parameter, task, answer in ADJUSTMENTS:
            with self.subTest(slug=slug):
                self.assertTrue(parameter.isidentifier())
                self.assertIn(parameter, task)
                self.assertIn("result", task)
                self.assertLessEqual(len(task), 125)
                self.assertEqual(tuple(answer(*args) for args in inputs), expected[slug])

    def test_both_inputs_matter_on_small_values(self):
        small = range(5)
        for slug, _, _, answer in ADJUSTMENTS:
            with self.subTest(slug=slug):
                self.assertTrue(any(len({answer(r, p) for r in small}) > 1 for p in small))
                self.assertTrue(any(len({answer(r, p) for p in small}) > 1 for r in small))

    def test_u32_bounds(self):
        for slug, _, _, answer in ADJUSTMENTS:
            with self.subTest(slug=slug):
                values = (answer(r, p) for r in range(5001) for p in range(21))
                self.assertTrue(all(type(value) is int and 0 <= value < 2**32 for value in values))


if __name__ == "__main__":
    unittest.main()
