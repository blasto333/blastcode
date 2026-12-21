"""Reject changes outside the reviewed cart subset. No compiler or prover required."""

from pathlib import Path
import runpy
import subprocess
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
CHECK = runpy.run_path(str(HERE / "check.py"))
source_operator = CHECK["source_operator"]
rust_operator = CHECK["rust_operator"]
reviewed_model = CHECK["reviewed_model"]
proof_module = CHECK["proof_module"]

SIGNATURE = "function total(x: u32, y: u32): u32"
DOCS = {"ok": True, "schema": "blasto.doc.v1", "functions": [
    {"name": "total", "line": 2, "signature": SIGNATURE, "pure": True},
    {"name": "main"},
]}
# A matching comment must never hide a change to the real function.
SOURCE = (f"// {SIGNATURE} {{ return x * y; }}\n{SIGNATURE} {{ return x * y; }}\n"
          + CHECK["TESTS"] + "\n" + CHECK["DEMO"])
RUST = """#![forbid(unsafe_code)]
#![allow(dead_code, unused_variables, unused_parens, non_snake_case)]
fn f_total(v_a: u32, v_b: u32) -> u32 {
    ({
v_a * v_b})
}
fn main() { blasto_operator_hook();
    println!("{}", f_total(5, 0));
}
fn blasto_check_tests() {
    let _ = (f_total(2, 2)) == (4);
}
static BLASTO_OPERATOR_SITES: &[(u32, usize, u32, u32)] = &[
    (5, 1, 3, 18),
];
static BLASTO_NAMES: &[&str] = &["main",
    "total",
];
""" + (HERE.parents[1] / "src/operator.rs.template").read_text(encoding="utf-8")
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
                source_operator(SOURCE.replace("{ return x * y; }\ntest", "{ return " + change + "; }\ntest"), DOCS)
        for before, after in [("): u32", "): u64"), ("x: u32", "x: i32"), ("return ", "")]:
            with self.subTest(before=before), self.assertRaises(SystemExit):
                source_operator(SOURCE.replace(before, after), DOCS)
        with self.assertRaises(SystemExit):
            source_operator(SOURCE.replace("x", "z"), DOCS)

    def test_reject_changed_source_surroundings(self):
        for change in [SOURCE.replace("//", "function fake(): void {} //"),
                       SOURCE.replace("0, 16", "0, 15"),
                       SOURCE.replace("total(5, 0)", "total(6, 0)"),
                       SOURCE + "test(total(3, 2) === 6);\n"]:
            with self.subTest(change=change), self.assertRaises(SystemExit):
                source_operator(change, DOCS)

    def test_reject_different_release_bytes(self):
        for target in ([], ["--target", "wasm32-wasip1"]):
            with self.subTest(target=target), tempfile.TemporaryDirectory() as tmp:
                work = Path(tmp)
                binary = "cart.wasm" if target else "cart"
                (work / binary).write_bytes(b"changed")

                def rebuild(cmd, *, cwd, **options):
                    self.assertEqual(cmd[0], "rustc")
                    self.assertEqual((cwd / "input.rs").read_bytes(), RUST.encode())
                    self.assertIn("overflow-checks=yes", cmd)
                    (cwd / cmd[cmd.index("-o") + 1]).write_bytes(b"correct")

                with patch.object(subprocess, "check_output"), patch.object(subprocess, "run", rebuild):
                    with self.assertRaisesRegex(SystemExit, "differs from a direct rebuild"):
                        CHECK["check_release"]("blasto", work, Path("cart.blasto"), target, RUST.encode())

    def test_reject_wrapping_or_spurious_output(self):
        for out, status, err in [(b"0\n", 0, b""),
                                 (b"0\n", 1, CHECK["OVERFLOW"]),
                                 (b"", 1, b"attempt to multiply with overflow"),
                                 (b"", 1, b"multiplication overflow in total at line 3, column 19"),
                                 (b"", 1, b"missing argument")]:
            def run(cmd, **options):
                p, q = map(int, cmd[1:])
                if p * q > 4294967295:
                    return subprocess.CompletedProcess(cmd, status, out, err)
                return subprocess.CompletedProcess(cmd, 0, f"{p * q}\n".encode(), b"")

            with self.subTest(out=out, status=status), patch.object(subprocess, "run", run):
                with self.assertRaisesRegex(SystemExit, "Expected checked overflow"):
                    CHECK["check_products"](["cart"])

    def test_reject_losing_high_half_at_largest_product(self):
        limit = (1 << 32) - 1

        def run(cmd, **options):
            p, q = map(int, cmd[1:])
            if p == q == limit:
                return subprocess.CompletedProcess(cmd, 0, b"1\n", b"")
            if p * q > limit:
                return subprocess.CompletedProcess(cmd, 1, b"", CHECK["OVERFLOW"])
            return subprocess.CompletedProcess(cmd, 0, f"{p * q}\n".encode(), b"")

        with patch.object(subprocess, "run", run), self.assertRaisesRegex(
                SystemExit, f"Expected checked overflow at price {limit}, quantity {limit}"):
            CHECK["check_products"](["cart"])

    def test_reject_rust_changes(self):
        for change in ["v_a / v_b", "v_b * v_a", "v_b * v_b", "let v_a = 0; v_a * v_b"]:
            with self.subTest(change=change), self.assertRaises(SystemExit):
                rust_operator(RUST.replace("v_a * v_b", change), CASES)
        for before, after in [("-> u32", "-> u64"), ("v_a: u32", "v_a: u8"),
                              ("(5, 1, 3, 18)", "(5, 1, 3, 19)"), ("blasto_operator_hook();", ""),
                              ("std::panic::set_hook", "unused"), ("(4);", "(3);"),
                              ("fn main()", "fn extra() {}\nfn main()")]:
            with self.subTest(before=before), self.assertRaises(SystemExit):
                rust_operator(RUST.replace(before, after), CASES)

    def test_reject_wrong_operator_even_if_both_match(self):
        source = source_operator(SOURCE.replace(" * ", " + "), DOCS)
        lowered = rust_operator(RUST.replace(" * ", " + "), CASES)
        self.assertEqual((source, lowered), ("+", "+"))
        for left, right in [("*", lowered), (source, "*"), (source, lowered)]:
            with self.subTest(left=left, right=right), self.assertRaises(SystemExit):
                reviewed_model(left, right, proof_module(left, right).encode())

    def test_price_boundary_matches_direct_multiplication(self):
        safe_price = CHECK["safe_price"]
        for bits in range(1, 9):
            limit = (1 << bits) - 1
            for quantity in range(limit + 1):
                expected = max(p for p in range(limit + 1) if p * quantity <= limit)
                self.assertEqual(safe_price(bits, quantity), expected, (bits, quantity))
        for q, expected in [(0, 4_294_967_295), (1, 4_294_967_295), (2, 2_147_483_647),
                            (65_536, 65_535), (4_294_967_295, 1)]:
            self.assertEqual(safe_price(32, q), expected)

    def test_distinct_negative_controls(self):
        model = SNAPSHOT.decode()
        variants = CHECK["negative_models"](model, proof_module("*", "+"))
        self.assertEqual({key for key, _, _ in variants}, {
            "wrong-lowering", "both-add", "silent-zero", "wrong-upper", "wrong-lower",
            "reversed-branch", "wrong-limit", "one-too-many", "zero-divisor", "narrow-product",
        })
        self.assertEqual(len({model, *(broken for _, broken, _ in variants)}), 11)
        for key, broken, names in variants:
            with self.subTest(key=key):
                self.assertTrue(names and set(names) <= set(CHECK["THEOREMS"]))
                with self.assertRaises(SystemExit):
                    reviewed_model("*", "*", broken.encode())

    def test_reject_missing_proof_or_changed_statement(self):
        for name in CHECK["THEOREMS"]:
            for token in (f"pub {name} :", f"\n{name} "):
                with self.subTest(token=token), self.assertRaises(SystemExit):
                    reviewed_model("*", "*", SNAPSHOT.replace(token.encode(), b""))


if __name__ == "__main__":
    unittest.main()
