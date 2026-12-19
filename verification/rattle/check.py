"""Compare one reviewed Blasto helper with two identities checked by Rattle's AnTT."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[1] / "examples/empty-cart.blasto"
PRICES = [*range(17), 65_535, 2_147_483_648, 4_294_967_295]
# The adapter deliberately recognizes a single function. Stop on a change to
# its signature, lowering or proof statement until someone reviews the mapping.
HELPER = """fn total(price: u32, quantity: u32) -> u32 !pure {
    price * quantity
}"""
EMITTED = """fn f_total(v_price: u32, v_quantity: u32) -> u32 {
    v_price * v_quantity
}"""
THEOREMS = {
    "empty_cart": "total price zero ≡ zero",
    "one_item": "total price one ≡ price",
}


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def output(*args):
    return subprocess.check_output(args, text=True, timeout=90)


def check_program(cli, work):
    source = SOURCE.read_text(encoding="utf-8")
    require(source.count("fn total(") == 1 and HELPER in source,
            "Review the Blasto function before reusing this proof.")
    rust = work / "cart.rs"
    output(cli, "build", SOURCE, "--emit=rust", "-o", rust)
    emitted = rust.read_text(encoding="utf-8")
    require(emitted.count("fn f_total(") == 1 and EMITTED in emitted,
            "Blasto's emitted function differs from the reviewed multiplication.")

    # Independent answers for 20 prices. Exercise the range syntax too, and
    # compare the generated cases rather than trusting only a pass count.
    cases = [(price, q, price if q else 0) for q in (0, 1) for price in PRICES]
    cases.append((2, 2, 4))
    expected = {f"    let _ = (f_total({p}, {q})) == ({answer});" for p, q, answer in cases}
    extra = "test for price in 0..16 { total(price, 1) == price }\n"
    for p, q, answer in cases:
        if p >= 16:
            extra += f"test total({p}, {q}) == {answer}\n"
    program = work / "cart.blasto"
    program.write_text(source + "\n" + extra, encoding="utf-8")
    extended = work / "cases.rs"
    output(cli, "build", program, "--emit=rust", "-o", extended)
    extended_code = extended.read_text(encoding="utf-8")
    require(extended_code.count("fn f_total(") == 1 and EMITTED in extended_code,
            "The extended test program changed the reviewed multiplication.")
    lines = extended_code.splitlines()
    checks = [line for line in lines if line.startswith("    let _ = ")]
    require(len(checks) == len(expected) and set(checks) == expected,
            "The compiler emitted different tests than the expected cart cases.")
    count = len(cases)
    for target in ([], ["--target", "wasm32-wasip1"]):
        result = json.loads(output(cli, "test", program, "--coverage", "--json", *target))
        require(result.get("ok") is True and result["tests"] == count
                and result["failures"] == [] and result["coverage"]["calls"] == {"total": count},
                "Cart tests did not all run and pass.")
        print(f"{target[-1] if target else 'native'} passed {count} calls to total.")


def check_proofs(antt, work):
    tools = antt / "target/release"
    model = (HERE / "Cart.antt").read_text(encoding="utf-8")
    equation = "total price quantity = price * quantity"
    require(model.splitlines().count(equation) == 1, "Review the AnTT definition of total.")
    for name, statement in THEOREMS.items():
        require(f"pub {name} : (price : ℕ) → {statement}" in model.splitlines(),
                f"Review the statement of {name}.")

    # Never reuse a proof cache, including for the deliberately wrong model.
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
        require(f'"blasto.{name}" :' in report and "axioms: none" in report,
                f"Missing theorem or unexpected axioms for {name}.")
        print(f"AnTT and antt-core checked blasto.{name}.")

    broken = model.replace(equation, "total price quantity = price + quantity")
    module.write_text(broken.replace("◌*◌", "◌+◌"), encoding="utf-8")
    bad = subprocess.run([tools / "antt", "check", "src"], cwd=project,
                         env=dict(os.environ, ANTT_CACHE_DIR=str(work / "negative")),
                         text=True, capture_output=True, timeout=120)
    errors = bad.stderr + bad.stdout
    require(bad.returncode == 1 and all(
        f"TypeMismatch: in `{name}`" in errors for name in THEOREMS
    ), "Expected both proofs to fail for addition.\n" + errors)
    print("AnTT rejected addition in the broken model.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, default=Path("target/release/blasto"))
    parser.add_argument("--antt", type=Path, help="Path to the pinned Rattle checkout's antt folder")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        check_program(args.blasto.resolve(), work)
        if args.antt:
            check_proofs(args.antt.resolve(), work)
        else:
            print("Execution checks only. No proof checker was run.")


if __name__ == "__main__":
    main()
