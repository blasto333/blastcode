"""Exercise the converter, optionally checking both compilers on fixed controls."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from variant import to_let_mut, to_var

COMPILERS = []


class Pairing(unittest.TestCase):
    def test_round_trip(self):
        source = r'''fn main() {
    let mut = 0; // let mut fake = 1;
    let var = "var t = 2; \"let mut x = 1;\"";
    if let mut a: [str] = text.split(var, ",") {
        let mut total: u32 = 0;
        for var in a { total = total + 1; }
    } else { let mut b: [str] = []; }
}'''
        paired = source.replace("let mut total", "var total").replace("let mut b", "var b")
        self.assertEqual(to_var(source), paired)
        self.assertEqual(to_let_mut(paired), source)

    def test_refuse_ambiguous_sources(self):
        for code in (
            "let // hidden\nmut n = 1;", "let mut  n = 1;", 'print("""Block""")',
            'print("unterminated)', "var a = 1; let mut b = 2;", "x = var a = 1;",
            "var mut n = 1;", "let mut t;", "var n;",
        ):
            for convert in (to_var, to_let_mut):
                with self.subTest(code=code, convert=convert), self.assertRaises(ValueError):
                    convert(code)


class Parsers(unittest.TestCase):
    def setUp(self):
        if not COMPILERS:
            self.skipTest("supply baseline and variant compiler paths")
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.path = Path(directory.name) / "main.blasto"

    def check(self, compiler, source, expected, *flags):
        self.path.write_text(source)
        result = subprocess.run(
            [compiler, "check", self.path, "--json", *flags],
            capture_output=True, cwd=self.path.parent, timeout=30,
            stdin=subprocess.DEVNULL,
        )
        self.assertEqual(result.returncode, int(not expected), (source, result))
        report = json.loads(result.stdout)
        self.assertIs(report["ok"], expected, report)
        self.assertEqual(self.path.read_text(), source)
        return report

    def test_disjoint_declarations(self):
        for body in (
            "let mut total = 0; total = total + 1; print(total)",
            "let mut var: u32 = 3; var = 4; print(var)",
            "if true { let mut mut = 1; mut = 2; print(mut) }",
            'let mut a: [str] = []; a.push("ok"); print(a[0])',
        ):
            source = "fn main() { " + body + " }"
            for i, program in enumerate([source, to_var(source)]):
                self.check(COMPILERS[i], program, True)
                other = self.check(COMPILERS[1 - i], program, False, "--suggest")
                self.assertEqual(other["code"], "parse")
                self.assertFalse(other.get("edits"))

    def test_unchanged_permissions_and_contextual_names(self):
        for compiler in COMPILERS:
            for source in (
                "fn main() { let mut = 2; let var = mut; print(var) }",
                "fn var(var: u32) -> u32 !pure { var } fn main() { print(var(4)) }",
                'fn main() { if let mut a: [str] = text.split("a,b", ",") '
                '{ a.push("c"); print(a[2]) } else { print("empty") } }',
            ):
                self.check(compiler, source, True)
            for source in (
                "fn main() { let n = 0; n = 1; }",
                "fn main() { let var = 0; var = 1; }",
                "fn main(n: u32) { n = 1; }",
                "fn main() { for n in [1] { n = 2; } }",
                "fn main() { let items = [1]; items.push(2); }",
                "fn main() { let mut x = 0; var y = 0; }",
                "fn main() { var mut x = 0; }",
                "fn main() { var x = 0; x += 1; }",
                "fn main() { let mut x = 0; x += 1; }",
                "fn main() { if var x = u8(2) { print(x) } else { print(0) } }",
            ):
                self.check(compiler, source, False)

    def test_matching_suggestions(self):
        for compiler, spelling in zip(COMPILERS, ("let mut", "var")):
            denied = self.check(compiler, "fn main() { let n = 1; n = 2; }", False, "--suggest")
            self.assertIn(f"`{spelling} n = 0;`", denied["hint"])
            self.assertFalse(denied.get("edits"))
            source = "fn main() { let n = 1\n" + spelling + " t = 1; t = t + n; print(t) }"
            report = self.check(compiler, source, False, "--suggest")
            self.assertEqual(report["edits"], [{"start": 21, "end": 22, "replace": ";\n"}])


if __name__ == "__main__":
    if len(sys.argv) == 3:
        COMPILERS = [Path(path).resolve() for path in sys.argv[1:]]
    elif len(sys.argv) != 1:
        raise SystemExit("Usage: test_variant.py [BASE_BINARY VAR_BINARY]")
    unittest.main(argv=sys.argv[:1])
