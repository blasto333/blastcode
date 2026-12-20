"""Check each teacher follow-up independently over its full input range."""
from itertools import accumulate
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from adjustments import ADJUSTMENTS
from teacher_steps import TEACHER_STEPS


# Each new player plays everyone already in the club.
MATCHES = list(accumulate(range(5020), initial=0))


def race_steps(a, b):
    moves = 0
    while a and b:
        if moves % 2 == 0:
            a -= 1
        else:
            b -= 1
        moves += 1
    return moves


def expected(r, k):
    clicks = r % 10 + k % 10
    parcel = r + k
    size = k + 1
    days = min(k, r)
    return {
        "dial": clicks - 10 if clicks >= 10 else clicks,
        "sale": r - (r // 2 if r >= k else 0),
        "panels": (r + k + 1) // 2 - (r + 1) // 2,
        "streak": r + k * (k + 1) // 2,
        "gifts": len(range(0, r, 2**k)),
        "digits": sum(parcel // place % 10 for place in (1, 10, 100, 1000)),
        "postage": 2 * len(range(0, r, size)) + len(range(size, r + 1, size)),
        "tickets": r // 10 + int(0 < k % 10 <= r % 10),
        "matches": MATCHES[r + k],
        "league": int(r >= k) + 2 * int(r > k),
        "savings": days * (2 * r + 1 - days) // 2,
        "path": 4 * k * (r + k),
        "rows": sum((r + 1) // n * n == r + 1 for n in range(1, k + 1)),
        "rewards": sum(n % 5 == 0 for n in range(r + 1, r + k + 1)),
        "stickers": max(r * k - k, 0),
        "race": race_steps(k, r),
    }


class TeacherSteps(unittest.TestCase):
    def test_distinct_lessons(self):
        self.assertEqual(len(TEACHER_STEPS), 16)
        slugs = {slug for slug, *_ in TEACHER_STEPS}
        self.assertEqual(slugs, expected(0, 0).keys())
        self.assertTrue(slugs.isdisjoint(slug for slug, *_ in ADJUSTMENTS))
        small = range(21)

        def table(answer):
            return tuple(tuple(answer(r, k) for k in small) for r in small)

        seen = {table(answer): slug for slug, _, _, answer in ADJUSTMENTS}
        for slug, parameter, task, answer in TEACHER_STEPS:
            with self.subTest(slug=slug):
                self.assertEqual(parameter, "k")
                self.assertRegex(task, r"\bk\b")
                self.assertRegex(task, r"\bresult\b")
                self.assertLessEqual(len(task), 125)
                values = table(answer)
                self.assertGreater(len(set(values)), 1)
                self.assertTrue(any(len(set(row)) > 1 for row in values))
                self.assertIsNone(seen.get(values), f"{slug} repeats {seen.get(values)}")
                seen[values] = slug

    def test_full_range(self):
        for r in range(5001):
            for k in range(21):
                answers = expected(r, k)
                for slug, _, _, answer in TEACHER_STEPS:
                    value = answer(r, k)
                    if type(value) is not int or not 0 <= value < 2**32 or value != answers[slug]:
                        self.fail(f"{slug}({r}, {k}) gave {value!r}, expected u32 {answers[slug]}")


if __name__ == "__main__":
    unittest.main()
