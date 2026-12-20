"""Check each training answer independently over its full input range."""
from inspect import signature
from itertools import product
from math import isqrt
from pathlib import Path
from runpy import run_path
import unittest


ACTIVITIES = run_path(str(Path(__file__).with_name("activities.py")))["ACTIVITIES"]


def stamp_total(days, cap):
    rising = min(days, cap)
    return rising * (rising + 1) // 2 + (days - rising) * cap


def spare_socks(red, blue):
    pairs = red // 2 + blue // 2
    return red + blue - 2 * pairs


def leftover_fruit(plums, pears):
    while plums >= 2 and pears:
        plums -= 2
        pears -= 1
    return plums + pears


EXPECTED = {
    "act_weekdays": lambda days: 5 * (days // 7) + min(days % 7, 5),
    "act_stamps": stamp_total,
    "act_socks": spare_socks,
    "act_ribbon": lambda inches: (isqrt(8 * inches + 1) - 1) // 2,
    "act_quilt": lambda rows, columns: (rows * columns + 1) // 2,
    "act_pool": lambda arrival, duration: max(0, min(17, arrival + duration) - max(9, arrival)),
    "act_fruit": leftover_fruit,
    "act_fine": lambda days: min(5, max(0, days - 2)) + 3 * max(0, days - 7),
}


class Activities(unittest.TestCase):
    def test_descriptions(self):
        self.assertCountEqual([entry[0] for entry in ACTIVITIES], EXPECTED.keys())
        for slug, parameters, task, answer in ACTIVITIES:
            with self.subTest(slug=slug):
                self.assertIn(len(parameters), (1, 2))
                self.assertEqual(parameters, tuple(signature(answer).parameters))
                for name in parameters:
                    self.assertRegex(name, r"^[a-z]+$")
                self.assertIn("return", task.lower())
                self.assertLess(len(task), 145)

    def test_all_inputs(self):
        for slug, parameters, _, answer in ACTIVITIES:
            for inputs in product(range(21), repeat=len(parameters)):
                with self.subTest(slug=slug, inputs=inputs):
                    result = answer(*inputs)
                    self.assertIs(type(result), int)
                    self.assertTrue(0 <= result <= 5000)
                    self.assertEqual(result, EXPECTED[slug](*inputs))


if __name__ == "__main__":
    unittest.main()
