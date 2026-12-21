"""Check one Blasto cart helper, its emitted Rust and two extracted arithmetic models."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[1] / "examples/empty-cart.blasto"
PRICES = [*range(17), 65_535, 2_147_483_648, 4_294_967_295]
THEOREMS = ("same_product", "empty_cart", "one_item", "empty_fits", "one_fits",
            "product_fits", "product_overflows", "split_product", "lower_fits",
            "upper_fits", "branch_agrees", "unsigned_base", "price_in_range",
            "safe_prices", "higher_prices", "guard_agrees", "u32_rule",
            "wide_exact", "wide_u32_rule")
# Only a single expression using both u32 parameters in declaration order.
# The two recognizers bind their own operand names. Only the Blasto side requires a return statement.
IDENT = r"[A-Za-z_][A-Za-z_0-9]*"
BLASTO = re.compile(
    rf"[ \t]*function\s+total\s*\(\s*({IDENT})\s*:\s*u32\s*,\s*({IDENT})\s*:\s*u32\s*\)"
    r"\s*:\s*u32\s*\{\s*return\s+\1\s*([*+])\s*\2\s*;\s*\}[ \t]*\n",
    re.ASCII,
)
RUST = re.compile(
    r"#!\[forbid\(unsafe_code\)\]\n"
    r"#!\[allow\(dead_code, unused_variables, unused_parens, non_snake_case\)\]\n"
    rf"fn f_total\((v_{IDENT}): u32, (v_{IDENT}): u32\) -> u32 \{{\n"
    r"    \(\{\n\1 ([*+]) \2\}\)\n\}\n"
    r'fn main\(\) \{ blasto_operator_hook\(\);\n    println!\("\{\}", f_total\(5, 0\)\);\n\}\n'
    r"fn blasto_check_tests\(\) \{\n"
    r"((?:    let _ = \(f_total\([0-9]+, [0-9]+\)\) == \([0-9]+\);\n)+)\}\n"
    r"static BLASTO_OPERATOR_SITES: &\[\(u32, usize, u32, u32\)\] = &\[\n"
    r"    \(5, 1, 3, 18\),\n\];\n"
    r'static BLASTO_NAMES: &\[&str\] = &\["main",\n    "total",\n\];\n'
    r"([\s\S]+)"
)
# Pin the entire reviewed panic hook independently of the compiler template.
HOOK_SHA256 = "c9c3fb8b9d246ebca973deb2ec42eadf48ced1c4e61cb7e8bb349490ce0d031b"
OVERFLOW = b"multiplication overflow in total at line 3, column 18"


# The public example has a constant main. Check the same helper with runtime
# inputs too, since an optimizer can evaluate 5 * 0 and remove the call entirely.
DEMO = """function main(): void {
    console.log(total(5, 0));
}
"""
TESTS = """test(total(2, 2) === 4);
test.each(0, 16, price => total(price, 0) === 0);
"""
INPUTS = """function main(price: u32, quantity: u32): void {
    console.log(total(price, quantity));
}
"""
RUST_DEMO = '    println!("{}", f_total(5, 0));'
RUST_INPUTS = """    let mut blasto_args = std::env::args_os().skip(1);
    let v_price = blasto_args.next().and_then(|s| s.into_string().ok()).and_then(|s| s.parse::<u32>().ok()).unwrap_or_else(|| { eprintln!("expected argument price: u32"); std::process::exit(2) });
    let v_quantity = blasto_args.next().and_then(|s| s.into_string().ok()).and_then(|s| s.parse::<u32>().ok()).unwrap_or_else(|| { eprintln!("expected argument quantity: u32"); std::process::exit(2) });
    if blasto_args.next().is_some() { eprintln!("unexpected extra argument"); std::process::exit(2) }
    println!("{}", f_total(v_price, v_quantity));"""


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
    require(all(not s.strip() or s.lstrip(" \t").startswith("//") for s in lines[:line - 1]),
            "Unexpected text before the helper.")
    suffix = "\n".join(lines[line - 1:])
    body = BLASTO.match(suffix)
    require(body, "Expected a single binary operation on the two u32 arguments of total.")
    require(suffix[body.end():].lstrip("\n") == TESTS + "\n" + DEMO,
            "Review changes to the cart tests or entry point.")
    a, b, op = body.groups()
    require(a != b and helper["signature"] == f"function total({a}: u32, {b}: u32): u32",
            "The source and type-checked signature must agree.")
    return op


def rust_operator(code, cases):
    helper = RUST.fullmatch(code)
    require(helper, "Review the generated Rust program before reusing the model.")
    a, b, op, tests, hook = helper.groups()
    require(hashlib.sha256(hook.encode("utf-8")).hexdigest() == HOOK_SHA256,
            "Review changes to the cart panic hook.")
    require(a != b, "The Rust arguments must be distinct.")
    checks = tests.splitlines()
    expected = {f"    let _ = (f_total({p}, {q})) == ({answer});" for p, q, answer in cases}
    require(len(checks) == len(cases) and set(checks) == expected,
            "The compiler emitted different tests than the expected cart cases.")
    return op


def proof_module(source, rust):
    # Only the two arithmetic operators vary. Addition in a cart expression
    # is a negative control. The separate high/low identity always uses both.
    require(source in ("*", "+") and rust in ("*", "+"), "Unsupported cart operator.")
    return f"""from std.Nat use ℕ, zero, one, ◌*◌, mul-one, ◌≤◌, ◌<◌, zero-le, le_of_eq, le_trans, dec_le, not-le_of_lt
from std.Logic use ite, if_pos, if_neg
from std.Option use Option, none, some
from std.Path use ◌≡◌, refl, sym, ap, ◌∙◌
from std.Nat use suc, ◌+◌, ◌/◌, ◌%◌, div-add-mod, mod-lt, le_of_suc-le-suc, zero-lt-suc
from std.Nat use div-lt_iff_lt-mul, lt_of_le_of_lt, mul-le-mul_left, le_step, mul-lt-mul_of_pos_right
from std.Nat use suc-le-suc, div-eq_of_lt, mod-eq_of_lt, le-div_iff_mul-le, one-mul, lt_of_not-le
from std.Nat use two, ◌^◌, pred, suc-pred-eq_of_pos, one-le-pow, max, div-le_self, div-one, le-pred_of_lt
from std.Nat use le_of_lt, lt_of_lt_of_le, pow-add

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

abbrev pub checked : ℕ → ℕ → ℕ → Option ℕ
checked price quantity limit =
    ite (dec_le (lowered price quantity) limit) (some (lowered price quantity)) none

pub product_fits : (price quantity limit : ℕ) → total price quantity ≤ limit →
    checked price quantity limit ≡ some (total price quantity)
product_fits price quantity limit h =
    if_pos (dec_le (lowered price quantity) limit) h (some (lowered price quantity)) none

pub product_overflows : (price quantity limit : ℕ) → limit < total price quantity →
    checked price quantity limit ≡ none
product_overflows price quantity limit h =
    if_neg (dec_le (lowered price quantity) limit) (not-le_of_lt h) (some (lowered price quantity)) none

-- Choosing the base as suc limit covers every positive base.
abbrev pub upper : ℕ → ℕ → ℕ
upper value limit = value / suc limit

abbrev pub lower : ℕ → ℕ → ℕ
lower value limit = value % suc limit

abbrev pub branch : ℕ → ℕ → Option ℕ
branch high low = ite (dec_le high zero) (some low) none

pub split_product : (price quantity limit : ℕ) →
    suc limit * upper (lowered price quantity) limit + lower (lowered price quantity) limit
      ≡ total price quantity
split_product price quantity limit =
    div-add-mod (lowered price quantity) (suc limit) ∙ sym (same_product price quantity)

pub lower_fits : (value limit : ℕ) → lower value limit ≤ limit
lower_fits value limit = le_of_suc-le-suc (mod-lt value (zero-lt-suc limit))

pub upper_fits : (price quantity limit : ℕ) → price ≤ limit → quantity ≤ limit →
    upper (lowered price quantity) limit ≤ limit
upper_fits price quantity limit hp hq =
    le_of_suc-le-suc ((div-lt_iff_lt-mul (zero-lt-suc limit)).1
      (lt_of_le_of_lt (mul-le-mul_left price (le_step hq))
        (mul-lt-mul_of_pos_right (suc-le-suc hp) (zero-lt-suc limit))))

pub branch_agrees : (price quantity limit : ℕ) →
    branch (upper (lowered price quantity) limit) (lower (lowered price quantity) limit)
      ≡ checked price quantity limit
branch_agrees price quantity limit = split (dec_le (total price quantity) limit)
  where
    value : ℕ
    value = total price quantity

    high : ℕ
    high = upper value limit

    low : ℕ
    low = lower value limit

    split : Dec (value ≤ limit) → branch high low ≡ checked price quantity limit
    split (yes h) =
        if_pos (dec_le high zero) (le_of_eq (div-eq_of_lt (suc-le-suc h))) (some low) none
        ∙ ap (λ (n : ℕ). some n) (mod-eq_of_lt (suc-le-suc h))
        ∙ sym (product_fits price quantity limit h)
    split (no h) =
        if_neg (dec_le high zero)
          (not-le_of_lt ((le-div_iff_mul-le (zero-lt-suc limit)).1
            (le_trans (le_of_eq (one-mul (suc limit))) (lt_of_not-le h))))
          (some low) none
        ∙ sym (product_overflows price quantity limit (lt_of_not-le h))

-- Model the boundary used by the executable tests for any unsigned width.
abbrev pub unsigned_max : ℕ → ℕ
unsigned_max bits = pred (two ^ bits)

pub unsigned_base : (bits : ℕ) → suc (unsigned_max bits) ≡ two ^ bits
unsigned_base bits = suc-pred-eq_of_pos (one-le-pow bits two (zero-lt-suc one))

-- For zero items every price in the input range is safe. Avoid division by zero.
abbrev pub safe_price : ℕ → ℕ → ℕ
safe_price bits quantity = unsigned_max bits / max one quantity

pub price_in_range : (bits quantity : ℕ) → safe_price bits quantity ≤ unsigned_max bits
price_in_range bits quantity = div-le_self (unsigned_max bits) (max one quantity)

pub safe_prices : (bits price quantity : ℕ) → price ≤ safe_price bits quantity →
    checked price quantity (unsigned_max bits) ≡ some (total price quantity)
safe_prices bits price zero h = product_fits price zero (unsigned_max bits) zero-le
safe_prices bits price (suc n) h =
    product_fits price (suc n) (unsigned_max bits) ((le-div_iff_mul-le (zero-lt-suc n)).0 h)

pub higher_prices : (bits price quantity : ℕ) → price ≤ unsigned_max bits →
    safe_price bits quantity < price → checked price quantity (unsigned_max bits) ≡ none
higher_prices bits price zero hp h =
    absurd (not-le_of_lt h (le_trans hp (le_of_eq (sym (div-one (unsigned_max bits))))))
higher_prices bits price (suc n) hp h =
    product_overflows price (suc n) (unsigned_max bits) ((div-lt_iff_lt-mul (zero-lt-suc n)).0 h)

-- This is the overflow decision made before forming a full product.
abbrev pub guarded : ℕ → ℕ → ℕ → Option ℕ
guarded bits price quantity =
    ite (dec_le price (safe_price bits quantity)) (some (total price quantity)) none

pub guard_agrees : (bits price quantity : ℕ) → price ≤ unsigned_max bits →
    guarded bits price quantity ≡ checked price quantity (unsigned_max bits)
guard_agrees bits price quantity hp = split (dec_le price (safe_price bits quantity))
  where
    split : Dec (price ≤ safe_price bits quantity) →
        guarded bits price quantity ≡ checked price quantity (unsigned_max bits)
    split (yes h) =
        if_pos (dec_le price (safe_price bits quantity)) h (some (total price quantity)) none
        ∙ sym (safe_prices bits price quantity h)
    split (no h) =
        if_neg (dec_le price (safe_price bits quantity)) h (some (total price quantity)) none
        ∙ sym (higher_prices bits price quantity hp (lt_of_not-le h))

-- With 32-bit prices the three independent arithmetic rules agree.
pub u32_rule : (price quantity : ℕ) → price < two ^ 32 →
    branch (lowered price quantity / (two ^ 32)) (lowered price quantity % (two ^ 32))
      ≡ guarded 32 price quantity
u32_rule price quantity hp =
    ap (λ (base : ℕ). branch (lowered price quantity / base) (lowered price quantity % base))
      (sym (unsigned_base 32))
    ∙ branch_agrees price quantity (unsigned_max 32)
    ∙ sym (guard_agrees 32 price quantity (le-pred_of_lt hp))

-- Keep exactly twice the input width before testing the high part.
abbrev pub wide : ℕ → ℕ → ℕ → ℕ
wide bits price quantity = lowered price quantity % (two ^ (bits + bits))

pub wide_exact : (bits price quantity : ℕ) → price < two ^ bits → quantity < two ^ bits →
    wide bits price quantity ≡ lowered price quantity
wide_exact bits price quantity hp hq =
    mod-eq_of_lt (lt_of_lt_of_le
      (lt_of_le_of_lt (mul-le-mul_left price (le_of_lt hq))
        (mul-lt-mul_of_pos_right hp (one-le-pow bits two (zero-lt-suc one))))
      (le_of_eq (sym (pow-add two bits bits))))

pub wide_u32_rule : (price quantity : ℕ) → price < two ^ 32 → quantity < two ^ 32 →
    branch (wide 32 price quantity / (two ^ 32)) (wide 32 price quantity % (two ^ 32))
      ≡ guarded 32 price quantity
wide_u32_rule price quantity hp hq =
    ap (λ (n : ℕ). branch (n / (two ^ 32)) (n % (two ^ 32)))
      (wide_exact 32 price quantity hp hq)
    ∙ u32_rule price quantity hp
"""


def reviewed_model(source, rust, snapshot):
    require(source == rust == "*", "Both cart expressions must use multiplication.")
    model = proof_module(source, rust)
    require(snapshot == model.encode("utf-8"),
            "The generated AnTT module differs from the reviewed Cart.antt.")
    return model


def check_release(cli, work, program, target, emitted):
    # Rebuild the inspected bytes with the same rustc and fixed release recipe
    # from src/backend.rs. Only compare within one job, on one host.
    wasm = bool(target)
    binary = work / (program.stem + (".wasm" if wasm else ""))
    output(cli, "build", program, "--release", *target, "-o", binary)
    directory = work / (binary.name + "-rebuild")
    directory.mkdir()
    filename = "output.wasm" if wasm else "output"
    (directory / "input.rs").write_bytes(emitted)
    subprocess.run([
        "rustc", "input.rs", "--crate-name", "blasto_main", "--edition=2021",
        "--error-format=short", "--color=never", "-C", "overflow-checks=yes",
        "--emit", "link", "-o", filename, "-O", "-C", "strip=debuginfo", *target,
    ], cwd=directory, check=True, timeout=90)
    artifact = binary.read_bytes()
    require(artifact and artifact == (directory / filename).read_bytes(),
            f"{binary.name} differs from a direct rebuild of the inspected Rust.")
    print(f"{binary.name} matches direct rustc rebuild, SHA-256 {hashlib.sha256(artifact).hexdigest()}")
    runner = ["node", "--no-warnings", HERE.parents[1] / "tests/wasi.mjs"] if wasm else []
    return [*runner, binary]


def safe_price(bits, quantity):
    # Match the AnTT boundary rule. Python uses unbounded integers here.
    return ((1 << bits) - 1) // max(1, quantity)


def check_products(command):
    def overflow(price, quantity):
        bad = subprocess.run([*command, str(price), str(quantity)], capture_output=True, timeout=30)
        require(bad.returncode > 0 and bad.stdout == b""
                and bad.stderr.splitlines()[:1] == [OVERFLOW],
                f"Expected checked overflow at price {price}, quantity {quantity}.")

    # Each pair straddles the largest fitting product for this quantity.
    limit = (1 << 32) - 1
    for q in (0, 1, 2, 3, 65_535, 65_536, limit):
        price = safe_price(32, q)
        good = subprocess.run([*command, str(price), str(q)], capture_output=True, timeout=30)
        require((good.returncode, good.stdout, good.stderr) == (0, f"{price * q}\n".encode(), b""),
                f"Wrong product at price {price}, quantity {q}.")
        if price < limit:
            overflow(price + 1, q)
    # The full product needs all 64 bits. Keeping only the low 32 would print 1.
    overflow(limit, limit)
    for args, error in [
        (["4294967296", "0"], b"expected argument price: u32\n"),
        (["1", "-1"], b"expected argument quantity: u32\n"),
        (["1", "2", "3"], b"unexpected extra argument\n"),
    ]:
        invalid = subprocess.run([*command, *args], capture_output=True, timeout=30)
        require((invalid.returncode, invalid.stdout, invalid.stderr) == (2, b"", error),
                f"Expected an input error for {args}.")


def check_boundary(cli, work, source, target):
    # For two items, try the last safe price and the first overflowing price.
    path = work / "boundary.blasto"
    args = [cli, "test", path, "--release", "--coverage", "--json", *target]
    path.write_bytes(source + b"\ntest(total(2147483647, 2) === 4294967294);\n")
    good = json.loads(output(*args))
    require(good.get("ok") is True and good["tests"] == 18
            and good["failures"] == [] and good["coverage"]["calls"] == {"total": 18},
            "Two items must fit at the last safe price.")
    path.write_bytes(source + b"\ntest(total(2147483648, 2) === 0);\n")
    bad = subprocess.run(args, text=True, capture_output=True, timeout=90)
    result = json.loads(bad.stdout)
    require(bad.returncode == 1 and result.get("code") == "runtime"
            and "attempt to multiply with overflow" in result["message"],
            "The first overflowing product must stop the program.")


def check_program(cli, work, machine=False):
    source = SOURCE.read_bytes()
    original = work / "cart.blasto"
    original.write_bytes(source)
    docs = json.loads(output(cli, "doc", original, "--json"))
    op = source_operator(source.decode("utf-8"), docs)
    rust = work / "cart.rs"
    output(cli, "build", original, "--emit=rust", "-o", rust)
    emitted = rust.read_bytes().decode("utf-8")
    initial = [(2, 2, 4)] + [(price, 0, 0) for price in range(16)]
    lowered = rust_operator(emitted, initial)
    model = reviewed_model(op, lowered, (HERE / "Cart.antt").read_bytes())
    wrong = rust_operator(emitted.replace(" * ", " + ", 1), initial)
    require(wrong == "+", "The changed Rust operator was not extracted.")

    dynamic = work / "inputs.blasto"
    dynamic.write_bytes(source.removesuffix(DEMO.encode()) + INPUTS.encode())
    dynamic_rust = work / "inputs.rs"
    output(cli, "build", dynamic, "--emit=rust", "-o", dynamic_rust)
    inspected = emitted.replace(RUST_DEMO, RUST_INPUTS).encode("utf-8")
    require(RUST_DEMO in emitted and dynamic_rust.read_bytes() == inspected,
            "The runtime-input variant must only change the reviewed entry point.")

    # Independent answers for 20 prices. Exercise the range syntax too.
    cases = [(price, q, price if q else 0) for q in (0, 1) for price in PRICES]
    cases.append((2, 2, 4))
    extra = "test.each(0, 16, price => total(price, 1) === price);\n"
    for p, q, answer in cases:
        if p >= 16:
            extra += f"test(total({p}, {q}) === {answer});\n"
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
        demo = check_release(cli, work, original, target, emitted.encode("utf-8"))
        result = subprocess.run(demo, capture_output=True, timeout=30)
        require((result.returncode, result.stdout, result.stderr) == (0, b"0\n", b""),
                "The original empty cart must print exactly 0 and a newline.")
        runtime = check_release(cli, work, dynamic, target, inspected)
        if machine and not target:
            # Inspect the exact release file we just compared, before running it.
            runpy.run_path(str(HERE / "machine.py"))["check_machine"](runtime[-1])
        check_products(runtime)
        print("Runtime arguments passed 7 products, 6 overflows and 3 invalid inputs.")
        check_boundary(cli, work, source, target)
        print(f"{target[-1] if target else 'native'} passed {count} calls to total "
              "with the expected demo output and both release overflow checks.")
    return model, proof_module(op, wrong)


def negative_models(model, wrong_lowering):
    def change(before, after):
        require(model.count(before) == 1, f"Missing unique expression for a negative check: {before}")
        return model.replace(before, after)

    overflow = "ite (dec_le (lowered price quantity) limit) (some (lowered price quantity)) none"
    branch = "ite (dec_le high zero) (some low) none"
    boundary = "unsigned_max bits / max one quantity"
    return [
        ("wrong-lowering", wrong_lowering, ("same_product",)),
        ("both-add", proof_module("+", "+"), ("empty_cart", "one_item")),
        ("silent-zero", change(overflow, overflow.removesuffix("none") + "(some zero)"),
         ("product_overflows",)),
        ("wrong-upper", change("value / suc limit", "value % suc limit"),
         ("split_product", "upper_fits", "branch_agrees")),
        ("wrong-lower", change("value % suc limit", "value / suc limit"),
         ("split_product", "lower_fits", "branch_agrees")),
        ("reversed-branch", change(branch, "ite (dec_le high zero) none (some low)"),
         ("branch_agrees",)),
        ("wrong-limit", change("pred (two ^ bits)", "two ^ bits"), ("unsigned_base",)),
        ("one-too-many", change(boundary, f"suc ({boundary})"),
         ("price_in_range", "safe_prices", "higher_prices")),
        ("zero-divisor", change(boundary, "unsigned_max bits / quantity"),
         ("price_in_range", "higher_prices")),
        ("narrow-product", change("two ^ (bits + bits)", "two ^ bits"), ("wide_exact",)),
    ]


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
    for variant, broken, names in negative_models(model, wrong_lowering):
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
    parser.add_argument("--machine", action="store_true",
                        help="Require the reviewed x86-64 Linux runtime-input instructions (GNU objdump)")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        models = check_program(args.blasto.resolve(), work, machine=args.machine)
        if args.antt:
            check_proofs(args.antt.resolve(), work, *models)
        else:
            print("Model comparison and execution checks only. No proof checker was run.")


if __name__ == "__main__":
    main()
