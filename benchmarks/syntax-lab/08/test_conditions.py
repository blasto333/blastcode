"""Offline checks for the session 08 spelling gate."""

import json
from pathlib import Path
import unittest

from conditions import convert, spans


class Conditions(unittest.TestCase):
    def assert_pair(self, bare, paren):
        for source, other, arm, target in ((bare, paren, "bare", "paren"),
                                            (paren, bare, "paren", "bare")):
            self.assertEqual(convert(source, arm, arm), source)
            self.assertEqual(convert(source, arm, target), other)
            self.assertRaises(ValueError, convert, source, target, target)
            self.assertEqual([source[a:b] for a, b in spans(source, arm)],
                             [other[a:b] for a, b in spans(other, target)])

    def test_nested_branches_and_grouped_operands(self):
        bare = ('if (a || b) && (!closed) {\n'
                '    if hits[i] != 0 { print(if ready { "yes" } else { "no" }) }\n'
                '} else if due(days) { print(false) }')
        paren = ('if ((a || b) && (!closed)) {\n'
                 '    if (hits[i] != 0) { print(if (ready) { "yes" } else { "no" }) }\n'
                 '} else if (due(days)) { print(false) }')
        self.assert_pair(bare, paren)
        self.assertEqual([bare[a:b] for a, b in spans(bare, "bare")],
                         ["(a || b) && (!closed)", "hits[i] != 0", "ready", "due(days)"])

    def test_preserve_literals_identifiers_comments_and_whitespace(self):
        prefix = ('let iffy = """☀\nif (fake) {"""; // if false {(\r\n'
                  'if // ignore this {\r\n ')
        expr = 'text.contains(iffy, "\\"if }") // ( \n || !skip_if'
        suffix = '  // }\n{ print("if ready {") }'
        self.assert_pair(prefix + expr + suffix, prefix + "(" + expr + ")" + suffix)
        self.assertEqual(convert("if(ok){}", "paren", "bare"), "if ok{}")
        self.assert_pair("if ready() {}", "if (ready()) {}")
        self.assertEqual(spans('print("if ready {")', "bare"), [])

    def test_reject_ambiguous_unsupported_and_mixed(self):
        for source in (
            "if {}", "if () {}", "if ((x)) {}", "if (x] {}", "if x",
            "if ? {}", "if (x &&) {}", "if x y {}", "if x = true {}", "if ((x) && ()) {}",
            "if (x {})", "f(if x) {}", "if (x) { if y {} }",
            "if x {} else if (y) {}", "if if x { a } else { b } {}",
            "if let x = xs[i] {}", "if (let x = xs[i]) {}", "if try set(xs, i, x) {}",
            'print("bad\\q")', 'print("""unterminated")', 'if x { print("oops) }',
        ):
            with self.subTest(source=source):
                for arm in ("bare", "paren"):
                    self.assertRaises(ValueError, convert, source, arm, arm)

    def test_saved_exercises(self):
        root = Path(__file__).resolve().parents[2] / "open-model"
        for path in ("fresh-reading-v2/reading.json", "fresh-writing-v2/tasks.json"):
            for row in json.loads((root / path).read_bytes()):
                bare = row["source"]
                if "if " not in bare or "if let " in bare:
                    continue
                with self.subTest(path=path, entry=row["id"]):
                    self.assertEqual(len(spans(bare, "bare")), bare.count("if "))
                    self.assert_pair(bare, convert(bare, "bare", "paren"))


if __name__ == "__main__":
    unittest.main()
