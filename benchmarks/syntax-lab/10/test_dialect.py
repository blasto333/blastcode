import unittest

from dialect import bounds, convert


class DialectTests(unittest.TestCase):
    def test_pairs(self):
        for a, b in (("0", "0"), ("7", "7"), ("9", "3"), ("3", "4"),
                     ("start", "stop"), ("1", "(end + 1)"), ("0", "len(names)"),
                     ("-1", "n + 1"), ("start + 2", "(n * 3 - 4) / 2")):
            with self.subTest(a=a, b=b):
                dots = "for i in " + a + ".." + b + " { print(i) }"
                call = "for i in range(" + a + ", " + b + ") { print(i) }"
                self.assertEqual(convert(dots, "dots", "range"), call)
                self.assertEqual(convert(call, "range", "dots"), dots)
                for source, own, wrong in ((dots, "dots", "range"), (call, "range", "dots")):
                    self.assertEqual(convert(source, own, own), source)
                    with self.assertRaises(ValueError):
                        convert(source, wrong, wrong)
                    (p, q, r, s), = bounds(source, own)
                    self.assertEqual((source[p:q], source[r:s]), (a, b))

    def test_only_loop_headers_change(self):
        data = (
            '/// for n in 1..=3 {\n'
            'test for i in 0..2 { next(i) == i }\n'
            'test for j in 0..=2 { next(j) == j }\n'
            'fn main() {\n'
            '  print("é \\" for i in range(1, 8) { //");\n'
            '  print("""\nfor i in 2..4 {\n""");\n'
            '  for item in ["0..2", "for"] { print(item) }\n'
            '  for n in list { for m in [1, 2, 3] { print(m) } }\n'
            '  for i in 0..count { for j in i..len(list) { print(j) } }\n'
            '}\n'
        )
        expected = data.replace("0..count", "range(0, count)").replace(
            "i..len(list)", "range(i, len(list))"
        )
        self.assertEqual(convert(data, "dots", "range"), expected)
        self.assertEqual(convert(expected, "range", "dots"), data)
        self.assertEqual([(data[i:j], data[k:l]) for i, j, k, l in bounds(data, "dots")],
                         [("0", "count"), ("i", "len(list)")])

    def test_whitespace_and_comments(self):
        data = "for i in 1 //start\n..//limit\n n + 1 { print(i) }"
        call = convert(data, "dots", "range")
        self.assertEqual(call, "for i in range(1 //start\n, //limit\n n + 1) { print(i) }")
        self.assertEqual(convert(call, "range", "dots"), data)
        self.assertEqual(convert("for i in range //x\n(1,n){}", "range", "dots"),
                         "for i in  //x\n1..n{}")
        self.assertEqual(convert("for i in(1)..2{}", "dots", "range"),
                         "for i in range((1), 2){}")

    def test_rejects_ambiguous_and_malformed_headers(self):
        for text in ("0..=n", "1..", "..2", "1..2..3", "0...n", "0..1 +", "1..2 3",
                     "range()", "range(n)", "range(n,)", "range(,n)", "range(1,2,3)",
                     "range(0..n)", "range(0, n)..2", "range(1, range(a, b))",
                     "range(1, n) + 1", "range(1, n", "range(0, len(a,b))",
                     "range(0, n +)", "if ok", "a..if ok", "[1..2]", "[1,]"):
            self.reject_both("for i in " + text + " {}")
        for text in ("for i of 1..3 {}", "for i in 1..3", "for i in range(0, 1)",
                     "for a in 0..n { for b in range(2, 3) {} }",
                     "fn range(a: u32, b: u32) -> u32 { a }", "let a = range(1, 2);",
                     'print("for i in 0..n {)', 'print("""for i in 1..2 {)'):
            self.reject_both(text)

    def reject_both(self, source):
        for dialect in ("dots", "range"):
            with self.subTest(source=source, dialect=dialect), self.assertRaises(ValueError):
                convert(source, dialect, dialect)


if __name__ == "__main__":
    unittest.main()
