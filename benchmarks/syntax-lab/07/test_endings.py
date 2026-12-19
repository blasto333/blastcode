"""Run with python3 -I -B test_endings.py, without a model or compiler."""

from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from endings import diagnostics, lower, render
from select_cases import select

ARMS = ("semicolon", "newline")


class Endings(unittest.TestCase):
    def test_every_exposed_reference(self):
        rows, _ = select()
        self.assertEqual(len(rows), 96)
        for row in rows:
            with self.subTest(task=row["id"]):
                stock, alternative = (render(row["source"], a) for a in ARMS)
                self.assertNotEqual(stock, alternative)
                for arm, other, text in (("semicolon", "newline", stock),
                                         ("newline", "semicolon", alternative)):
                    self.assertEqual(lower(text, arm), stock)
                    self.assertFalse(any(diagnostics(text, arm).values()))
                    with self.assertRaises(ValueError):
                        lower(text, other)

    def test_literal_comment_spacing_result_and_crlf(self):
        stock = r'''/// data ; // }
fn helper(n: i32) -> str !pure {
    let label = "🌙; \"\\ // }";   // leave ; print() here
    if n == 0 { label } else { "x;\n" } // result
}

fn main() {
    print("a;"); // } print(2)
    print(helper(0))
    // final print above
}'''.replace("\n", "\r\n")
        expected = stock.replace('}";   //', '}"   //').replace('"); //', '") //')
        self.assertEqual(render(stock, "newline"), expected)
        self.assertEqual(lower(expected, "newline"), stock)
        self.assertFalse(any(diagnostics(expected, "newline").values()))

    def test_optional_print_before_else_and_close(self):
        source = '''fn main(ok: bool) {
    if ok {
        print("yes"); // comment
    } else {
        print("no");
    }
}'''
        for arm in ARMS:
            self.assertEqual(render(source, arm), source.replace(";", ""))
        self.assertEqual(lower(source, "semicolon"), source.replace(";", ""))
        with self.assertRaises(ValueError):
            lower(source, "newline")

    def test_assignment_guard_and_loop(self):
        source = '''fn main() {
    let mut n = 0;
    for i in 0..=3 {
        if let x = u32(i) {
            n = n + x;
        } else if i == 0 {
            continue;
        } else {
            break;
        }
    }
    print(n)
}'''
        self.assertEqual(lower(source.replace(";", ""), "newline"), source)
        for arm in ARMS:
            with self.assertRaises(ValueError):
                lower(source.replace("break;", "break"), arm)

    def test_reject_ambiguous_or_malformed_forms(self):
        for body in ["let x = 1 +\n2", "let x = a\n+ b", "let x = 2\n- 1",
                     "let x = a\n[0]", "print(\n1)", "print(a\n)", "print()",
                     'print("bad)', 'print("""x;""")', r'print("x\q")', "print(x);;",
                     "let x = 1; print(x)", "let x = 1 print(x)", "if true { print(1) }",
                     "return 1", "x += 1", "break", "print(1)\rprint(2)", "/* ; */"]:
            for arm in ARMS:
                with self.subTest(body=body, arm=arm), self.assertRaises(ValueError):
                    lower("fn main() {\n" + body + "\n}", arm)
        for tail in ["x;", "let x = 1;\nx;", "let x = 1\n-1", "let x = f\n(1)",
                     "let x = a\n[0]", "x\ny", "return x", "break", ""]:
            for arm in ARMS:
                with self.subTest(tail=tail, arm=arm), self.assertRaises(ValueError):
                    lower("fn f() -> i32 {\n" + tail + "\n}\nfn main() {\nprint(f())\n}", arm)

    def test_no_phantom_missing_endings_on_unsupported_calls(self):
        for line in ('let x = std::min(3, n);', 'let n = s.as_bytes().len();',
                     'print(foo(";").unsupported()); // ;'):
            self.assertEqual(diagnostics(line, "semicolon")["missing_delimiters"], 0)
            self.assertEqual(diagnostics(line, "newline")["unexpected_semicolons"], 1)

    def test_diagnostics_even_on_rejections(self):
        answer = '''fn main() {
    let x = 1; print(x) print("a; print(y)") // let y = 2;
    ???
    if true { let y = 2 print(y) }
    print(1)
}'''
        self.assertEqual(diagnostics(answer, "semicolon"),
                         dict(missing_delimiters=3, line_joins=3, unexpected_semicolons=0))
        self.assertEqual(diagnostics(answer, "newline"),
                         dict(missing_delimiters=3, line_joins=3, unexpected_semicolons=1))
        self.assertEqual(diagnostics("let x = 1\nlet y = 2", "semicolon")["missing_delimiters"], 2)
        self.assertEqual(diagnostics("print(1);;\n}", "newline")["unexpected_semicolons"], 2)


if __name__ == "__main__":
    unittest.main()
