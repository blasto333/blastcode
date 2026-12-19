import unittest

from spellings import census, lower, translate


class Spellings(unittest.TestCase):
    def test_only_type_slots_change(self):
        short = '''record Entry { label: str, ready: bool }
fn shop.ok(labels: [str], ready: bool) -> bool !pure { ready }
fn main(s: str) {
    let mut flags: [bool] = [];
    let label: str = s;
    let item = Entry(label: label, ready: false);
    print(item.label)
}'''
        long = '''record Entry { label: string, ready: boolean }
fn shop.ok(labels: [string], ready: boolean) -> boolean !pure { ready }
fn main(s: string) {
    let mut flags: [boolean] = [];
    let label: string = s;
    let item = Entry(label: label, ready: false);
    print(item.label)
}'''
        self.assertEqual(translate(short), long)
        self.assertEqual(lower(long, "long"), short)
        self.assertEqual(lower(short, "short"), short)
        for source, wrong in ((short, "long"), (long, "short")):
            with self.assertRaises(ValueError):
                lower(source, wrong)

    def test_trivia_literals_and_longer_names(self):
        source = r'''/// fn main(a: string, b: boolean)
fn first(stripe: // x: bool
str, boolean_flag: bool) -> str {
    let strings = """x: string
    // -> boolean " π""";
    let escaped = "b: bool, \"a: string\", \\ //";
    stripe
}'''
        expected = source.replace("\nstr,", "\nstring,").replace(": bool)", ": boolean)")
        expected = expected.replace("-> str {", "-> string {")
        self.assertEqual(translate(source), expected)
        self.assertEqual(census(source), dict(str=2, bool=1, string=0, boolean=0, mixed=False))

    def test_mixed_and_opposite(self):
        for source in ("fn main(a: str, b: boolean)", "fn f(s: string) -> str",
                       "fn f(a: bool) -> boolean"):
            self.assertTrue(census(source)["mixed"])
            for arm in ("short", "long"):
                with self.assertRaises(ValueError):
                    lower(source, arm)
        self.assertFalse(census("fn main(a: string, b: boolean)")["mixed"])

    def test_collisions_are_never_translated(self):
        for source in ("fn main(string: u32) {}", "let boolean = true;",
                       "print(str(x))", "Entry(label: string)", '@GET "/" -> string'):
            self.assertFalse(any(census(source).values()))
            for arm in ("short", "long"):
                with self.assertRaises(ValueError):
                    lower(source, arm)

    def test_malformed_literal_does_not_hide_a_mixed_prefix(self):
        prefix = 'fn main(s: string, b: bool) { print('
        for tail in ('"x: str', '"""x: str"', r'"\q"', '/* x: str */'):
            self.assertEqual(census(prefix + tail), census(prefix))
            with self.assertRaises(ValueError):
                translate(tail)

    def test_integer_names_extrema_and_ranges(self):
        for bits in (8, 16, 32, 64):
            for signed in (False, True):
                ty = ("i" if signed else "u") + str(bits)
                low = -(2 ** (bits - 1)) if signed else 0
                high = 2 ** (bits - signed) - 1
                source = f"fn main(n: {ty}, s: str) {{ for i in {low}..={high} {{ print(s) }} }}"
                self.assertEqual(translate(source), source.replace(": str", ": string"))


if __name__ == "__main__":
    unittest.main()
