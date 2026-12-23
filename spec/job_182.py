"""Check GCD with one zero using python3 -I spec/job_182.py [--native PATH_TO_BLASTO]."""

import argparse
import json
import math
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
MAX = 2**32 - 1


def gcd(a, b):
    """Return the GCD for unsigned Spec inputs with at least one positive value."""
    if any(type(n) is not int or not 0 <= n <= MAX for n in (a, b)):
        raise ValueError("Expected two unsigned 32-bit integers.")
    # Reject this pair before math.gcd can return 0 for it.
    if a == b == 0:
        raise ValueError("Invalid GCD inputs (0, 0).")
    return math.gcd(a, b)


def exercise(work, checkers, zero, positive):
    # Spec ranges apply to individual arguments. Use one fixture per zero position.
    interface = {
        "version": 2, "operation": f"gcd.zero-{zero}.v1", "revision": 1,
        "inputs": {
            zero: {"min": 0, "max": 0, "unit": "integer"},
            positive: {"min": 1, "max": MAX, "unit": "integer"},
        },
        "output": {"min": 0, "max": MAX, "unit": "integer"},
    }
    examples = [
        {"id": name, "rule": "Return the nonzero input.",
         "inputs": {zero: 0, positive: n}, "expected": n}
        for name, n in (("one", 1), ("ordinary", 42), ("maximum", MAX))
    ]
    draft = {**interface, "purpose": "Find the greatest common divisor with one zero.",
             "examples": examples}

    def save(name, data):
        path = work / f"{zero}-{name}.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def check(label, code, expected, *args):
        for name, command in checkers.items():
            result = subprocess.run([*command, *args], capture_output=True, timeout=5)
            if result.returncode != code or result.stderr or json.loads(result.stdout) != expected:
                raise SystemExit(f"{name} failed {label} with {zero}=0 (exit {result.returncode}).")

    spec = save("spec", draft)
    rows = [{"id": row["id"], "inputs": row["inputs"], "actual": gcd(**row["inputs"])}
            for row in examples]
    report = {**interface, "target": "python", "results": rows}
    check("GCD", 0, {"state": "examples-match", "target": "python", "examples": 3},
          spec, "--results", save("correct", report), "--target", "python")

    # Zero is a representable result, so returning it for 42 is a wrong answer.
    rows[1]["actual"] = 0
    check("wrong answer", 4, {"state": "mismatch", "target": "python", "failed": ["ordinary"]},
          spec, "--results", save("wrong", report), "--target", "python")

    # Reject the inputs before issuing a plan, independently of any reported answer.
    examples[-1]["inputs"] = {"a": 0, "b": 0}
    invalid = {"state": "invalid", "message": f"{positive} needs a whole number from 1 to {MAX}."}
    check("two zeros", 1, invalid, save("invalid", draft), "--plan")
    print(f"With {zero}=0, GCD returned {positive} for 1, 42 and {MAX}. "
          "Reporting 0 instead of 42 produced a mismatch (exit 4).")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, help="also run a local Blasto checker")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = {"reference": [*node, HERE / "check.mjs"]}
    if args.native:
        checkers["native"] = [args.native.resolve(), "spec", "check"]

    try:
        gcd(0, 0)
    except ValueError:
        pass
    else:
        raise SystemExit("Expected gcd(0, 0) to be invalid.")

    scratch = HERE.parent / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job-182-") as directory:
        exercise(Path(directory), checkers, "a", "b")
        exercise(Path(directory), checkers, "b", "a")
    print("GCD(0, 0) raised ValueError and both plans were rejected as invalid (exit 1).")
    print("Native and reference agreed." if args.native else "Ran the reference checker only.")


if __name__ == "__main__":
    main()
