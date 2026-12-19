"""Check the writing contract without compiling or running any program."""
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from contract import contract
from syntax import translate


class ContractTest(unittest.TestCase):
    def setUp(self):
        self.row = {
            "helper": "area",
            "source": "fn area(rows: u32, columns: u32) -> u32 !pure { rows * columns }\n"
                      "fn main(rows: u32, columns: u32) { print(area(rows, columns)) }",
        }

    def replace(self, old, new):
        return contract(self.row, self.row["source"].replace(old, new), "suffix")

    def test_fixture_contracts(self):
        data = Path(__file__).resolve().parents[2] / "open-model"
        count = 0
        for path in ("cards-writing.json", "focus-writing.json", "mixed-writing.json",
                     "fresh-writing-v2/tasks.json"):
            for row in json.loads((data / path).read_text(encoding="utf-8")):
                if row.get("group") != "helpers":
                    continue
                count += 1
                for arm in ("prefix", "suffix"):
                    with self.subTest(path=path, task=row["id"], arm=arm):
                        code = translate(row["source"], "suffix", arm)
                        self.assertTrue(contract(row, code, arm)["ok"])
                        wrong = "prefix" if arm == "suffix" else "suffix"
                        self.assertTrue(contract(row, code, wrong)["wrong_mark"])
        self.assertEqual(count, 32)

    def test_omissions_and_mixed_markings(self):
        omitted = self.replace("!pure", "")
        self.assertTrue(omitted["missing_mark"])
        self.assertTrue(omitted["signatures"])
        self.assertFalse(omitted["ok"])
        self.assertTrue(self.replace("fn area", "pure fn area")["wrong_mark"])
        self.assertTrue(self.replace("fn area", "fn count")["helper_missing"])
        broken = self.replace("}", "")
        self.assertFalse(broken["parsed"])
        self.assertFalse(broken["ok"])

    def test_wrong_signature_or_call(self):
        for old, new in (("-> u32", "-> i32"), ("rows: u32", "rows: i64"),
                         ("fn main(rows:", "fn main(count:"), ("fn area(rows:", "fn area(count:")):
            self.assertFalse(self.replace(old, new)["signatures"])
        swapped = self.replace("area(rows, columns)", "area(columns, rows)")
        self.assertFalse(swapped["calls"])
        self.assertFalse(swapped["unused"])

    def test_flow(self):
        target = "print(area(rows, columns))"
        aliases = "let r = rows; let a: u32 = area(r, columns); let result = a; print(result)"
        self.assertTrue(self.replace(target, aliases)["ok"])
        for replacement in ("let a = area(rows, columns); print(rows * columns)",
                            "print(rows * columns) // print(area(rows, columns))\n",
                            'print("area(rows, columns)")',
                            "if false { print(area(rows, columns)) } else { print(rows * columns) }"):
            report = self.replace(target, replacement)
            self.assertFalse(report["ok"])
            self.assertTrue(report["unused"])

    def test_doc_tests(self):
        directive = "/// test area(2, 2) == 4\n"
        self.assertFalse(self.replace("fn area", directive + "/// Example\nfn area")["ok"])
        self.assertTrue(self.replace("fn area", directive + "\nfn area")["ok"])
        self.assertTrue(self.replace("fn area", "// Example\nfn area")["ok"])
        self.assertTrue(self.replace("print(area(rows, columns))",
                                     "print((area((rows), columns)))")["ok"])

    def test_effects(self):
        for statement in ('print(rows)', 'fail("stop")', 'main(rows, columns)'):
            report = self.replace("rows *", statement + "; rows *")
            self.assertTrue(report["side_effect"])
            self.assertFalse(report["ok"])
        harmless = 'let label = "fail( main("; // print(x)\nlet mut n = rows; n = n * columns; n'
        self.assertFalse(self.replace("rows * columns", harmless)["side_effect"])

    def test_two_calls_in_order(self):
        self.row = {
            "helper": "tidy",
            "source": "fn tidy(name: str) -> str !pure { text.upper(text.trim(name)) }\n"
                      "fn main(first: str, second: str) { print(tidy(first)); print(tidy(second)) }",
        }
        self.assertFalse(self.replace("tidy(second)", "text.upper(text.trim(second))")["calls"])
        self.assertFalse(self.replace("tidy(second)", "tidy(first)")["calls"])
        self.assertFalse(self.replace("tidy(first)", "tidy(second)")["calls"])
        self.assertTrue(self.replace("print(tidy(second))", "let x = tidy(second); print(x)")["ok"])


if __name__ == "__main__":
    unittest.main()
