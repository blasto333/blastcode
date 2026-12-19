"""Standalone spelling checks. These do not compile or run model replies."""
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from dialect import lower, updates, variant


def program(body):
    return f"fn main(n: u32) {{ let mut x = 0; {body} print(x) }}"


class Dialect(unittest.TestCase):
    def test_round_trip(self):
        src = program("for i in 1..=n { x = x + i; } if x == 0 { x = x + 1; }")
        alt = program("for i in 1..=n { x += i; } if x == 0 { x += 1; }")
        self.assertEqual(variant(src), alt)
        self.assertEqual(lower(alt, "plus"), src)
        self.assertEqual(lower(src, "current"), src)
        for arm, right, wrong in (("plus", alt, src), ("current", src, alt)):
            self.assertEqual(updates(right, arm), [("x", "i"), ("x", "1")])
            self.assertRaises(ValueError, lower, wrong, arm)
            self.assertRaises(ValueError, lower, program("x = x + n; x += n;"), arm)

    def test_trivia_and_types(self):
        prefix = r'print("\"// x *= n; }"); // x += n;' + "\n"
        for rhs in ("n", "x", "255", "true", '"wrong type"'):
            src = program(f"{prefix}x= x +\n{rhs} ;")
            alt = program(f"{prefix}x+=\n{rhs} ;")
            self.assertEqual(variant(src), alt)
            self.assertEqual(lower(alt, "plus"), src)
            self.assertEqual(updates(alt, "plus"), [("x", rhs)])

    def test_leave_overwrites_alone(self):
        src = program("x = x - n; x = n + 1; x = n;")
        for arm in ("current", "plus"):
            self.assertEqual(lower(src, arm), src)
            self.assertEqual(updates(src, arm), [])

    def test_only_plain_unshadowed_mutable_locals(self):
        for body in ("n += x;", "y += n;", "x.value += n;", "x[n] += 1;",
                     "let y = 1; y += n;", "if true { let x = 1; x += n; }",
                     "let mut x = n; x += 1;", "for x in [n] { x += n; }",
                     "if let x = list[0] { x += 1; }", "if true { let mut y = n; } y += n;"):
            with self.subTest(body=body):
                self.assertRaises(ValueError, lower, program(body), "plus")
        self.assertRaises(ValueError, lower,
                          "fn f() { let mut x = 0; } fn main() { x += 1; }", "plus")

    def test_no_ambiguous_translation(self):
        for body in ("x *= n;", "x -= n;", "x + = n;", "x += ;", "x += n",
                     "x = x + n + 1;", "x = n + x;", "x = (x + n);",
                     "x = x // comment\n + n;", "x += n + 1;", "x += value();",
                     "x += n[0];", "x += (n);", 'print("x += n;);', "} x += n;"):
            for arm in ("current", "plus"):
                with self.subTest(body=body, arm=arm):
                    self.assertRaises(ValueError, lower, program(body), arm)


if __name__ == "__main__":
    unittest.main()
