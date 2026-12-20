"""Check each amount against a second calculation on its entire input range."""

from inspect import signature
from itertools import product
from pathlib import Path
from runpy import run_path
import unittest


AMOUNTS = run_path(str(Path(__file__).with_name("amounts.py")))["AMOUNTS"]


def ribbon(strips, length):
    # Count each centimeter once, even where strips overlap.
    return len({i * (length - 1) + offset
                for i in range(strips) for offset in range(length)})


def leftovers(coins, players):
    while players and coins >= players:
        coins -= players
    return coins


def crop(width, height):
    # Keep the square in the upper left corner.
    return sum(x >= height or y >= width
               for x in range(width) for y in range(height))


def hike(flat, steep):
    blocks = [2] * flat + [3] * steep
    return sum(blocks) + (5 if len(set(blocks)) == 2 else 0)


EXPECTED = {
    "amt_parking": lambda h: sum(3 if hour < 2 else 1 for hour in range(h)),
    "amt_lift": lambda a, b: sum(3 for _ in range(min(a, b), max(a, b))),
    "amt_ribbon": ribbon,
    "amt_coins": leftovers,
    "amt_cards": lambda r, b: 4 * r if r == b else r + b,
    "amt_practice": lambda days: sum(min(day, 5) for day in range(1, days + 1)),
    "amt_crop": crop,
    "amt_cooler": lambda t: min(abs(t - target) for target in range(4, 9)),
    "amt_beads": lambda n: max(range(1, n + 1, 2), default=0),
    "amt_receipt": lambda n: min((20, 10, 0), key=lambda bill: abs(n - bill)),
    "amt_hike": hike,
    "amt_meal": lambda s, r: next(t for t in range(24) if t >= s and t - r >= 3),
}


class AmountTests(unittest.TestCase):
    def test_lesson_contract(self):
        self.assertEqual(len(AMOUNTS), 12)
        self.assertEqual({slug for slug, *_ in AMOUNTS}, set(EXPECTED))
        for slug, parameters, task, answer in AMOUNTS:
            with self.subTest(slug=slug):
                self.assertIsInstance(parameters, tuple)
                self.assertIn(len(parameters), (1, 2))
                self.assertEqual(tuple(signature(answer).parameters), parameters)
                self.assertLessEqual(len(task), 145)
                for name in parameters:
                    self.assertRegex(name, r"^[a-z]+$")
                    self.assertRegex(task, rf"\b{name}\b")

    def test_all_inputs(self):
        for slug, parameters, _, answer in AMOUNTS:
            for args in product(range(21), repeat=len(parameters)):
                with self.subTest(slug=slug, args=args):
                    value = answer(*args)
                    self.assertIs(type(value), int)
                    self.assertTrue(0 <= value <= 5000)
                    self.assertEqual(value, EXPECTED[slug](*args))


if __name__ == "__main__":
    unittest.main()
