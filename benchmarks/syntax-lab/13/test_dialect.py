"""Check the two local CLIs on trusted parser fixtures, without model replies."""

import argparse
import json
from pathlib import Path
import subprocess
import tempfile
import unittest


EXAMPLES = Path(__file__).resolve().parents[3] / "examples"


class DialectTests(unittest.TestCase):
    def invoke(self, cli, source, command, *args, success=True):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "input.blasto"
            path.write_text(source, encoding="utf-8")
            process = subprocess.run(
                [cli, command, path.name, *args], cwd=directory, capture_output=True,
                timeout=30,
            )
            self.assertEqual(process.returncode, 0 if success else 1, process)
            self.assertEqual(source, path.read_text(encoding="utf-8"))
            if command == "build":
                return (path.parent / "output.rs").read_bytes()
            return json.loads(process.stdout)

    def reject(self, cli, source, expected=None):
        report = self.invoke(cli, source, "check", "--json", "--suggest", success=False)
        self.assertEqual(report["code"], "parse")
        self.assertNotIn("edits", report)
        if expected:
            self.assertEqual(report["message"], f"expected `{expected}`")

    def test_result_type_and_purity_checks(self):
        prices = (EXAMPLES / "prices.blasto").read_text(encoding="utf-8")
        for cli, separator in ((arrow, " ->"), (colon, ":")):
            source = prices.replace(") -> u32", ")" + separator + " u32")
            self.reject(cli, source.replace(" !pure", ""))
            wrong = source.replace("u32 !pure", "bool !pure")
            report = self.invoke(cli, wrong, "check", "--json", success=False)
            self.assertEqual(report["code"], "compile")

    def test_equivalent_declarations_and_emitted_rust(self):
        # These fixtures contain @GET field arrows, list arguments, pure
        # helpers, final expressions, tests and an untyped main.
        for name, pure in (("eligibility", True), ("eligibility", False),
                           ("prices", True), ("web", True), ("hello", False)):
            with self.subTest(name=name, pure=pure):
                original = (EXAMPLES / f"{name}.blasto").read_text(encoding="utf-8")
                if name == "eligibility" and not pure:
                    original = original.replace(" !pure", "").replace(
                        "fn main() {", 'fn main() { // ) -> bool\n    let note = ") -> str";'
                    )
                # Replace only the exact declarations from these known fixtures.
                docs = self.invoke(arrow, original, "doc", "--json")
                alternative = original
                for fn in docs["functions"]:
                    if fn["name"] != "main":
                        self.assertEqual(fn["pure"], pure)
                        old = fn["signature"]
                        self.assertEqual(original.count(old), 1)
                        self.assertEqual(old.count(") -> "), 1)
                        fn["signature"] = old.replace(") -> ", "): ")
                        alternative = alternative.replace(old, fn["signature"])
                self.assertEqual(docs, self.invoke(colon, alternative, "doc", "--json"))
                emit = ("build", "--emit=rust", "-o", "output.rs")
                self.assertEqual(self.invoke(arrow, original, *emit),
                                 self.invoke(colon, alternative, *emit))
                if name != "hello":
                    self.reject(arrow, alternative, "->")
                    self.reject(colon, original, ":")

    def test_reject_mixed_and_malformed(self):
        source = (EXAMPLES / "eligibility.blasto").read_text(encoding="utf-8")
        mixed = source.replace(") -> bool", "): bool")
        self.reject(arrow, mixed, "->")
        self.reject(colon, mixed, ":")
        for cli, separator in ((arrow, " ->"), (colon, ":")):
            good = source.replace(") ->", ")" + separator)
            for old, new in (
                (")" + separator, ")"),
                (")" + separator, ") ->:"),
                (")" + separator, "): ->"),
                ("age: u8", "age -> u8"),
                ("bool !pure", "boolean !pure"),
                ("str !pure", "str pure"),
                ("fn main()", "fn main()" + separator + " u32"),
                ("age >= 18", "return age >= 18;"),
            ):
                with self.subTest(cli=cli, old=old, new=new):
                    self.reject(cli, good.replace(old, new))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("arrow", type=Path)
    parser.add_argument("colon", type=Path)
    args = parser.parse_args()
    arrow, colon = args.arrow.resolve(), args.colon.resolve()
    unittest.main(argv=[__file__])
