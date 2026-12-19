from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from plan import exercises, variants
from syntax import declarations, mark_references, mask, translate


class PurityTests(unittest.TestCase):
    def test_exercises(self):
        counts = {"read": 0, "write": 0}
        for skill, key, _, row, _ in exercises():
            if skill == "repair":  # same references as writing
                continue
            counts[skill] += 1
            with self.subTest(skill=skill, task=key):
                original = row["source"]
                suffix = mark_references(original)
                if skill == "write":
                    self.assertEqual(suffix, original)
                prefix = translate(suffix, "suffix", "prefix")
                self.assertEqual(variants(original), {"suffix": suffix, "prefix": prefix})
                self.assertEqual(translate(prefix, "prefix"), suffix)
                for source, arm in ((suffix, "suffix"), (prefix, "prefix")):
                    self.assertEqual(translate(source, arm, arm), source)
                    decls = declarations(source)
                    self.assertTrue(all(d.mark == arm for d in decls if d.name != "main"))
                    self.assertEqual(self.bodies(source), self.bodies(original))
                with self.assertRaises(ValueError):
                    translate(prefix, "suffix")
                with self.assertRaises(ValueError):
                    translate(suffix, "prefix")
        self.assertEqual(counts, {"read": 32, "write": 32})

    @staticmethod
    def bodies(source):
        return {d.name: source[d.body_start:d.end] for d in declarations(source)}

    def test_comments_strings_and_local_names(self):
        lead = "// π } fn main() { !pure\r\nrecord Sale { paid: bool }\r\n"
        body = r''' {
    let note = "\" // } !pure {";
    let multiline = """pure fn trap() -> u32 !pure {
        // }
    """;
    let pure = sale.paid; // !pure
    !pure
}
fn main() { print(shop.due(Sale(paid: true))) }
'''
        suffix = lead + "fn shop.due(sale: Sale) -> bool !pure" + body
        prefix = lead + "pure fn shop.due(sale: Sale) -> bool" + body
        self.assertEqual(translate(suffix, "suffix", "prefix"), prefix)
        self.assertEqual(translate(prefix, "prefix"), suffix)
        self.assertEqual(len(mask(suffix)), len(suffix))
        self.assertNotIn("trap", mask(suffix))
        self.assertIn("!pure", mask(body))

    def test_whitespace_comments_and_omissions(self):
        source = "pure // first\nfn due() -> u32 // second\n{ 0 } fn main(){}"
        self.assertEqual(translate(source, "prefix"),
                         "// first\nfn due() -> u32 !pure // second\n{ 0 } fn main(){}")
        suffix = "fn fee()->u32!// second\npure{0}"
        self.assertEqual(translate(suffix, "suffix", "prefix"),
                         "pure fn fee()->u32// second\n{0}")
        missing = "fn fee() -> u32 { print(1); 0 } fn main(){}"
        self.assertEqual(declarations(missing)[0].mark, "missing")
        for arm in ("suffix", "prefix"):
            self.assertEqual(translate(missing, arm), missing)

    def test_invalid_or_ambiguous(self):
        mixed = "pure fn add(n:u32)->u32 !pure { n }"
        self.assertEqual(declarations(mixed)[0].mark, "mixed")
        for bad in (
            mixed, "fn a()->u32 !pure{0} pure fn b()->u32{0}",
            "pure /// test a() == 0\nfn a() -> u32 {0}",
            "pure fn main(){}", "fn main() !pure {}", "fn main() -> u32 {0}",
            "pure pure fn a()->u32{0}", "fn a()->u32 !pure !pure {0}",
            "fn a()->u32 !purely {0}", "fn a()->u32 !pure {0} fn a()->u32{0}",
            "fn main(){pure fn nested()->u32{0}}", "fn a(){0}", "fn a()->u32{{0}",
            'fn main(){ print("""oops) }', 'fn main(){ print("oops) }',
            r'fn main(){ print("\q") }', 'pure "note" fn a()->u32{0}',
            "fn main(){} test a() == 1", "@GET \"/\" fn a()->u32 !pure{0}",
        ):
            for arm in ("prefix", "suffix"):
                with self.subTest(source=bad, arm=arm), self.assertRaises(ValueError):
                    translate(bad, arm)


if __name__ == "__main__":
    unittest.main()
