"""Run python3 -I spec/job_078.py [--native PATH_TO_BLASTO] from the repository root."""

import argparse
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent


def example(quantity):
    return {
        "id": f"cart-{quantity}",
        "rule": "Each item costs five cents.",
        "inputs": {"price": 5, "quantity": quantity},
        "expected": 5 * quantity,
    }


def measure(plan, error=None):
    result = subprocess.run(
        [sys.executable, "-I", "-B", HERE / "measure.py"],
        input=json.dumps(plan).encode(), capture_output=True, timeout=5,
    )
    if error is not None:
        if result.returncode != 1 or result.stdout != b"" or result.stderr.strip() != error:
            raise AssertionError(f"Expected rejection with empty stdout and {error!r}, got {result!r}")
        return
    result.check_returncode()
    return json.loads(result.stdout)


def fixture(path, cart, examples):
    path.write_text(json.dumps({**cart, "examples": examples}), encoding="utf-8")
    # The runner receives only the interface, IDs and arguments.
    header = {key: cart[key] for key in ("version", "operation", "revision", "inputs", "output")}
    cases = [{"id": row["id"], "inputs": row["inputs"]} for row in examples]
    return {**header, "cases": cases}


def exercise(work, checkers):
    def check(path, expected, *args, status=0):
        for command in checkers:
            result = subprocess.run([*command, path, *args], capture_output=True, timeout=5)
            if result.returncode != status or json.loads(result.stdout) != expected:
                raise AssertionError(f"Unexpected reply from {command[0]} for {path.name}: {result!r}")

    cart = json.loads((HERE / "cart.blastospec").read_text(encoding="utf-8"))
    examples = [example(quantity) for quantity in range(64)]
    spec = work / "cart.json"
    plan = fixture(spec, cart, examples)
    check(spec, plan, "--plan")

    report = measure(plan)
    report["results"].reverse()
    remaining = {row["id"]: row for row in examples}
    for result in report["results"]:
        row = remaining.pop(result["id"], None)
        if row is None or result["inputs"] != row["inputs"] or result["actual"] != row["expected"]:
            raise AssertionError(f"Unexpected result for {result['id']}")
    if remaining:
        raise AssertionError(f"Missing results for {sorted(remaining)}")
    saved = work / "reversed.json"
    saved.write_text(json.dumps(report), encoding="utf-8")
    check(spec, {"state": "examples-match", "target": "python", "examples": 64},
          "--results", saved, "--target", "python")

    extra = work / "extra.json"
    measure(fixture(extra, cart, examples + [example(64)]), b"Provide 1 to 64 cases.")
    check(extra, {"state": "invalid", "message": "Provide 1 to 64 examples."}, "--plan", status=1)

    # Keep the last ID unique so only the input pair is repeated.
    repeated = {**examples[0], "id": examples[-1]["id"]}
    duplicate = work / "duplicate.json"
    measure(fixture(duplicate, cart, examples[:-1] + [repeated]), b"Repeated case inputs.")
    check(duplicate, {"state": "invalid", "message": "Repeated or contradictory example inputs."},
          "--plan", status=1)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, help="also check with a local Blasto binary")
    args = parser.parse_args()
    # Node 20 needs this flag for the JSON number validation in data.mjs.
    node = ["node"]
    if subprocess.check_output(["node", "--version"]).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = [[*node, HERE / "check.mjs"]]
    if args.native:
        checkers.append([args.native.resolve(), "spec", "check"])

    scratch = HERE.parent / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch) as folder:
        exercise(Path(folder), checkers)
    print("All 64 cart totals matched by ID after reversal.")
    print("Python rejected case 65 and the repeated final input with zero bytes on stdout.")
    print("Reference and native checks passed." if args.native else "Reference checks passed.")


if __name__ == "__main__":
    main()
