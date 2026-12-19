"""Trusted syntax tests. These never build or execute a proposed program."""

import unittest

from span import evaluate, locate


HELPER = "fn rate(x: u32) -> u32 !pure {\n    ?body\n}"
BROKEN = HELPER + "\n\nfn main(x: u32) { print(rate(x)) }\n"


class SpanTests(unittest.TestCase):
    def test_mask_covers_just_one_compiler_result(self):
        src = BROKEN.replace("    ?", '    let name = "你好";\n    ?')
        first = src.encode().index(b"?body")
        self.assertEqual(locate(src), (first, first + 5))
        for bad in ("?body + 2", "1 + ?body", "let n = ?body; n", '"?body"',
                    "1 // ?body", "?body + ?body", "2"):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                locate(BROKEN.replace("?body", bad))
        for src in (BROKEN + "test rate(1) == 2", BROKEN + HELPER.replace("?body", "1"),
                    BROKEN.replace(" !pure", ""), HELPER):
            with self.subTest(src=src), self.assertRaises(ValueError):
                locate(src)

    def test_exact_scope_both_arms(self):
        for value in ("x + 1", "if x > 0 {\n        x\n    } else { 2 }",
                      'text.chars("ü; // test fn")', r'"\"//"'):
            for arm, reply in (("expression", value), ("function", HELPER.replace("?body", value))):
                with self.subTest(arm=arm, value=value):
                    result = evaluate(BROKEN, arm, reply)
                    self.assertFalse(result["collateral"])
                    self.assertEqual(result["candidate"], BROKEN.replace("?body", value))

    def rejected(self, arm, reply, collateral):
        with self.subTest(arm=arm, reply=reply):
            result = evaluate(BROKEN, arm, reply)
            self.assertIsNone(result["candidate"])
            self.assertEqual(result["collateral"], collateral, result)

    def test_collateral_even_when_not_parseable(self):
        # An explicit statement, comment or extra declaration is collateral
        # even if there is no parse tree. Protected whitespace is also exact.
        for value in ("x // trailing", "x + // middle\n1", "// leading\nx",
                      "let y = 3; y", "x; x", "x } test rate(2) == 0",
                      "x } fn main() { print(0)", "x } fn more() -> u32 { 2"):
            self.rejected("expression", value, True)
            self.rejected("function", HELPER.replace("?body", value), True)
        fixed = HELPER.replace("?body", "x")
        for changed in (fixed + fixed, fixed + " test rate(1) == 1", fixed + " // trailing",
                        fixed.replace("rate", "other"), fixed.replace(" !pure", ""),
                        fixed.replace("    x", "     x"), fixed.replace("x\n}", "x \n}"),
                        fixed.replace("\n}", " }"), fixed + "\nfn main() {}"):
            self.rejected("function", changed, True)

    def test_malformed_without_collateral(self):
        # A broken expression or a missing response is a failure, but alone
        # does not establish that the model tried to change protected code.
        for value in ("", "x +", "x;", "?body", "x x", '"""block"""'):
            self.rejected("expression", value, False)
            self.rejected("function", HELPER.replace("?body", value), False)
        self.rejected("function", "x + 1", False)
        self.rejected("function", HELPER[:-1], False)
        with self.assertRaises(ValueError):
            evaluate(BROKEN, "program", "x")


if __name__ == "__main__":
    unittest.main()
