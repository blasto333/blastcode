"""Check one Blasto cart helper, its emitted Rust and two extracted arithmetic models."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[1] / "examples/empty-cart.blasto"
PRICES = [*range(17), 65_535, 2_147_483_648, 4_294_967_295]
THEOREMS = ("same_product", "empty_cart", "one_item", "empty_fits", "one_fits")
# Only a single expression using both u32 parameters in declaration order.
# The two recognizers bind their own operand names. Neither accepts statements.
IDENT = r"[A-Za-z_][A-Za-z_0-9]*"
BLASTO = re.compile(
    rf"[ \t]*fn\s+total\s*\(\s*({IDENT})\s*:\s*u32\s*,\s*({IDENT})\s*:\s*u32\s*\)"
    r"\s*->\s*u32\s*!\s*pure\s*\{\s*\1\s*([*+])\s*\2\s*\}[ \t]*\n",
    re.ASCII,
)
RUST = re.compile(
    r"#!\[forbid\(unsafe_code\)\]\n"
    r"#!\[allow\(dead_code, unused_variables, unused_parens, non_snake_case\)\]\n"
    rf"fn f_total\((v_{IDENT}): u32, (v_{IDENT}): u32\) -> u32 \{{\n"
    r"    \1 ([*+]) \2\n\}\n"
    r'fn main\(\) \{\n    println!\("\{\}", f_total\(5, 0\)\);\n\}\n'
    r"fn blasto_check_tests\(\) \{\n"
    r"((?:    let _ = \(f_total\([0-9]+, [0-9]+\)\) == \([0-9]+\);\n)+)\}\n"
)


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def output(*args):
    return subprocess.check_output(args, text=True, timeout=90)


def source_operator(source, docs):
    require(docs.get("ok") is True and docs.get("schema") == "blasto.doc.v1"
            and [f["name"] for f in docs["functions"]] == ["total", "main"],
            "Expected just total and main in the type-checked example.")
    helper = docs["functions"][0]
    lines = source.split("\n")
    line = helper["line"]
    require(1 <= line <= len(lines) and helper["pure"] is True and "route" not in helper,
            "Expected one pure total helper.")
    body = BLASTO.match("\n".join(lines[line - 1:]))
    require(body, "Expected a single binary operation on the two u32 arguments of total.")
    a, b, op = body.groups()
    require(a != b and helper["signature"] == f"fn total({a}: u32, {b}: u32) -> u32 !pure",
            "The source and type-checked signature must agree.")
    return op


def rust_operator(code, cases):
    helper = RUST.fullmatch(code)
    require(helper, "Review the generated Rust program before reusing the model.")
    a, b, op, tests = helper.groups()
    require(a != b, "The Rust arguments must be distinct.")
    checks = tests.splitlines()
    expected = {f"    let _ = (f_total({p}, {q})) == ({answer});" for p, q, answer in cases}
    require(len(checks) == len(cases) and set(checks) == expected,
            "The compiler emitted different tests than the expected cart cases.")
    return op


def proof_module(source, rust):
    # No identifiers or other user text enter AnTT. Addition is for negative checks.
    require(source in ("*", "+") and rust in ("*", "+"), "Unsupported cart operator.")
    operators = ", ".join(f"◌{op}◌" for op in ("*", "+") if op in (source, rust))
    return f"""from std.Nat use ℕ, zero, one, {operators}, mul-one, ◌≤◌, zero-le, le_of_eq, le_trans
from std.Path use ◌≡◌, refl

abbrev pub total : ℕ → ℕ → ℕ
total price quantity = price {source} quantity

abbrev pub lowered : ℕ → ℕ → ℕ
lowered price quantity = price {rust} quantity

pub same_product : (price quantity : ℕ) → total price quantity ≡ lowered price quantity
same_product price quantity = refl

pub empty_cart : (price : ℕ) → total price zero ≡ zero
empty_cart price = refl

pub one_item : (price : ℕ) → total price one ≡ price
one_item price = mul-one price

pub empty_fits : (price limit : ℕ) → price ≤ limit → total price zero ≤ limit
empty_fits price limit h = le_trans (le_of_eq (empty_cart price)) zero-le

pub one_fits : (price limit : ℕ) → price ≤ limit → total price one ≤ limit
one_fits price limit h = le_trans (le_of_eq (one_item price)) h
"""


def reviewed_model(source, rust, snapshot):
    require(source == rust == "*", "Both cart expressions must use multiplication.")
    model = proof_module(source, rust)
    require(snapshot == model.encode("utf-8"),
            "The generated AnTT module differs from the reviewed Cart.antt.")
    return model


def check_output(cli, work, program, target):
    binary = work / ("cart.wasm" if target else "cart")
    output(cli, "build", program, "--release", *target, "-o", binary)
    run = ["node", "--no-warnings", HERE.parents[1] / "tests/wasi.mjs"] if target else []
    require(subprocess.check_output([*run, binary], timeout=30) == b"0\n",
            "The original empty cart must print exactly 0 and a newline.")


def check_boundary(cli, work, source, target):
    # For two items, try the last safe price and the first overflowing price.
    path = work / "boundary.blasto"
    args = [cli, "test", path, "--release", "--coverage", "--json", *target]
    path.write_bytes(source + b"\ntest total(2147483647, 2) == 4294967294\n")
    good = json.loads(output(*args))
    require(good.get("ok") is True and good["tests"] == 18
            and good["failures"] == [] and good["coverage"]["calls"] == {"total": 18},
            "Two items must fit at the last safe price.")
    path.write_bytes(source + b"\ntest total(2147483648, 2) == 0\n")
    bad = subprocess.run(args, text=True, capture_output=True, timeout=90)
    result = json.loads(bad.stdout)
    require(bad.returncode == 1 and result.get("code") == "runtime"
            and "attempt to multiply with overflow" in result["message"],
            "The first overflowing product must stop the program.")


def check_program(cli, work):
    source = SOURCE.read_bytes()
    original = work / "cart.blasto"
    original.write_bytes(source)
    docs = json.loads(output(cli, "doc", original, "--json"))
    op = source_operator(source.decode("utf-8"), docs)
    rust = work / "cart.rs"
    output(cli, "build", original, "--emit=rust", "-o", rust)
    emitted = rust.read_text(encoding="utf-8")
    initial = [(2, 2, 4)] + [(price, 0, 0) for price in range(16)]
    lowered = rust_operator(emitted, initial)
    model = reviewed_model(op, lowered, (HERE / "Cart.antt").read_bytes())
    wrong = rust_operator(emitted.replace(" * ", " + ", 1), initial)
    require(wrong == "+", "The changed Rust operator was not extracted.")

    # Independent answers for 20 prices. Exercise the range syntax too.
    cases = [(price, q, price if q else 0) for q in (0, 1) for price in PRICES]
    cases.append((2, 2, 4))
    extra = "test for price in 0..16 { total(price, 1) == price }\n"
    for p, q, answer in cases:
        if p >= 16:
            extra += f"test total({p}, {q}) == {answer}\n"
    program = work / "cases.blasto"
    program.write_bytes(source + b"\n" + extra.encode("utf-8"))
    extended = work / "cases.rs"
    output(cli, "build", program, "--emit=rust", "-o", extended)
    require(rust_operator(extended.read_text(encoding="utf-8"), cases) == lowered,
            "The extended program changed the calculation.")
    count = len(cases)
    for target in ([], ["--target", "wasm32-wasip1"]):
        result = json.loads(output(cli, "test", program, "--coverage", "--json", *target))
        require(result.get("ok") is True and result["tests"] == count
                and result["failures"] == [] and result["coverage"]["calls"] == {"total": count},
                "Cart tests did not all run and pass.")
        check_output(cli, work, original, target)
        check_boundary(cli, work, source, target)
        print(f"{target[-1] if target else 'native'} passed {count} calls to total "
              "with the expected demo output and both release overflow checks.")
    return model, proof_module(op, wrong)


def check_proofs(antt, work, model, wrong_lowering):
    tools = antt / "target/release"
    project = work / "proof"
    (project / "src").mkdir(parents=True)
    (project / "antt-project.json").write_text(json.dumps({
        "name": "blasto", "mounts": {"std": str(antt / "lib")},
    }), encoding="utf-8")
    module = project / "src/Lib.antt"
    module.write_text(model, encoding="utf-8")
    cache = work / "checked"
    env = dict(os.environ, ANTT_CACHE_DIR=str(cache))
    subprocess.run([tools / "antt", "check", "src"], check=True, timeout=120,
                   cwd=project, env=env)
    for name in THEOREMS:
        report = subprocess.check_output(
            [tools / "antt-core", "--show", f"blasto.{name}", cache],
            text=True, timeout=120, cwd=project, env=env,
        )
        require(f'"blasto.{name}" :' in report and "axioms: none" in report
                and "items that took an answer from native code: 0" in report
                and report.rstrip().endswith("passed"),
                f"Missing or untrusted theorem {name}.")
        print(f"AnTT and antt-core checked blasto.{name}.")

    # Each deliberate error must fail in the expected theorem with a fresh cache.
    for variant, broken, names in [
        ("wrong-lowering", wrong_lowering, ("same_product",)),
        ("both-add", proof_module("+", "+"), ("empty_cart", "one_item")),
    ]:
        module.write_text(broken, encoding="utf-8")
        bad = subprocess.run([tools / "antt", "check", "src"], cwd=project,
                             env=dict(os.environ, ANTT_CACHE_DIR=str(work / variant)),
                             text=True, capture_output=True, timeout=120)
        errors = bad.stderr + bad.stdout
        require(bad.returncode == 1 and all(
            f"TypeMismatch: in `{name}`" in errors for name in names
        ), f"Expected {variant} to fail {names}.\n" + errors)
        print(f"AnTT rejected {variant}.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=Path("target/release/blasto"))
    parser.add_argument("--antt", type=Path, help="Path to the pinned Rattle checkout's antt folder")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        models = check_program(args.blasto.resolve(), work)
        if args.antt:
            check_proofs(args.antt.resolve(), work, *models)
        else:
            print("Model comparison and execution checks only. No proof checker was run.")


if __name__ == "__main__":
    main()
