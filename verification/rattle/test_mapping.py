"""Reject changes outside the reviewed cart subset. No compiler or prover required."""

from pathlib import Path
import runpy
import unittest

HERE = Path(__file__).resolve().parent
CHECK = runpy.run_path(str(HERE / "check.py"))
source_operator = CHECK["source_operator"]
rust_operator = CHECK["rust_operator"]
reviewed_model = CHECK["reviewed_model"]
proof_module = CHECK["proof_module"]

SIGNATURE = "fn total(x: u32, y: u32) -> u32 !pure"
DOCS = {"ok": True, "schema": "blasto.doc.v1", "functions": [
    {"name": "total", "line": 2, "signature": SIGNATURE, "pure": True},
    {"name": "main"},
]}
# A matching comment must never hide a change to the real function.
SOURCE = f"// {SIGNATURE} {{ x * y }}\n{SIGNATURE} {{ x * y }}\nfn main() {{}}\n"
RUST = """#![forbid(unsafe_code)]
#![allow(dead_code, unused_variables, unused_parens, non_snake_case)]
fn f_total(v_a: u32, v_b: u32) -> u32 {
    v_a * v_b
}
fn main() {
    println!("{}", f_total(5, 0));
}
fn blasto_check_tests() {
    let _ = (f_total(2, 2)) == (4);
}
"""
CASES = [(2, 2, 4)]
SNAPSHOT = (HERE / "Cart.antt").read_bytes()


class CartMapping(unittest.TestCase):
    def test_parameter_names_do_not_enter_the_model(self):
        source = source_operator(SOURCE, DOCS)
        lowered = rust_operator(RUST, CASES)
        self.assertEqual(reviewed_model(source, lowered, SNAPSHOT), proof_module("*", "*"))

    def test_reject_source_changes(self):
        for change in ["x - y", "x * x", "y * x", "let x = 0; x * y", "x * y + 1"]:
            with self.subTest(change=change), self.assertRaises(SystemExit):
                source_operator(SOURCE.replace("{ x * y }\nfn", "{ " + change + " }\nfn"), DOCS)
        for before, after in [("-> u32", "-> u64"), ("x: u32", "x: i32"), ("!pure", "")]:
            with self.subTest(before=before), self.assertRaises(SystemExit):
                source_operator(SOURCE.replace(before, after), DOCS)
        with self.assertRaises(SystemExit):
            source_operator(SOURCE.replace("x", "z"), DOCS)

    def test_reject_rust_changes(self):
        for change in ["v_a / v_b", "v_b * v_a", "v_b * v_b", "let v_a = 0; v_a * v_b"]:
            with self.subTest(change=change), self.assertRaises(SystemExit):
                rust_operator(RUST.replace("v_a * v_b", change), CASES)
        for before, after in [("-> u32", "-> u64"), ("v_a: u32", "v_a: u8"),
                              ("(4);", "(3);"), ("fn main()", "fn extra() {}\nfn main()")]:
            with self.subTest(before=before), self.assertRaises(SystemExit):
                rust_operator(RUST.replace(before, after), CASES)

    def test_reject_wrong_operator_even_if_both_match(self):
        source = source_operator(SOURCE.replace(" * ", " + "), DOCS)
        lowered = rust_operator(RUST.replace(" * ", " + "), CASES)
        self.assertEqual((source, lowered), ("+", "+"))
        for left, right in [("*", lowered), (source, "*"), (source, lowered)]:
            with self.subTest(left=left, right=right), self.assertRaises(SystemExit):
                reviewed_model(left, right, proof_module(left, right).encode())

    def test_reject_missing_proof_or_changed_statement(self):
        for name in CHECK["THEOREMS"]:
            for token in (f"pub {name} :", f"\n{name} "):
                with self.subTest(token=token), self.assertRaises(SystemExit):
                    reviewed_model("*", "*", SNAPSHOT.replace(token.encode(), b""))


if __name__ == "__main__":
    unittest.main()
