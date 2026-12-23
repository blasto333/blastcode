"""Run python3 -I spec/job_166.py [--native] to replay synthetic strength reports.

The fixture uses an illustrative minimum of eight and contains only counts and flags.
Use --native to also check .scratch/target/debug/blasto from this copy.
"""

import argparse
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parent / ".scratch"
MINIMUM = 8


def replay(work, checkers):
    def save(name, data):
        path = work / f"{name}.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    header = {"version": 2, "operation": "password.strength.v1", "revision": 1}
    interface = {
        **header,
        "inputs": {
            "length": {"min": 0, "max": 4294967295, "unit": "characters"},
            "has_symbol": {"min": 0, "max": 1, "unit": "flag"},
        },
        "output": {"min": 0, "max": 1, "unit": "strong"},
    }
    # Hold symbol presence fixed so the two examples isolate the length rule.
    spec = save("strength", {
        **interface,
        "purpose": f"Check a synthetic {MINIMUM}-character minimum. Strong is 1 and weak is 0.",
        "examples": [
            {"id": "minimum", "rule": "Exactly the minimum passes.",
             "inputs": {"length": MINIMUM, "has_symbol": 1}, "expected": 1},
            {"id": "below", "rule": "One character short fails.",
             "inputs": {"length": MINIMUM - 1, "has_symbol": 1}, "expected": 0},
        ],
    })

    def check(code, expected, *args):
        for name, command in checkers.items():
            result = subprocess.run([*command, spec, *args], capture_output=True, timeout=5)
            if result.returncode != code or result.stderr or json.loads(result.stdout) != expected:
                raise AssertionError(
                    f"{name} {args[-1].name} expected exit {code} and {expected}, "
                    f"got exit {result.returncode} and {result.stdout!r} {result.stderr!r}"
                )

    def report(name, at, below, short_length=MINIMUM - 1):
        # Record the measured inputs and answers independently of the examples.
        return save(name, {**interface, "target": "synthetic", "results": [
            {"id": "minimum", "inputs": {"length": MINIMUM, "has_symbol": 1}, "actual": at},
            {"id": "below", "inputs": {"length": short_length, "has_symbol": 1}, "actual": below},
        ]})

    target = ("--target", "synthetic", "--results")
    check(0, {"state": "examples-match", "target": "synthetic", "examples": 2},
          *target, report("exact", 1, 0))
    for name, at, below, failed in [
        ("too-strict", 0, 0, ["minimum"]),
        ("too-lenient", 1, 1, ["below"]),
    ]:
        check(4, {"state": "mismatch", "target": "synthetic", "failed": failed},
              *target, report(name, at, below))

    # A weak result two characters short cannot cover the adjacent length.
    check(1, {"state": "invalid", "message": "Different inputs for example below. "
              f"Report used length={MINIMUM - 2}, spec requires length={MINIMUM - 1}."},
          *target, report("wrong-length", 1, 0, MINIMUM - 2))

    symbols = {
        **header, "scenario": "symbols", "inputs": {"length": MINIMUM, "has_symbol": 0},
        "question": "At the minimum length, is a password strong without a symbol?",
    }
    for answer in (0, 1):
        check(1, {"state": "invalid", "message": "Check fields in proposal."},
              "--proposal", save(f"answered-{answer}", {**symbols, "expected": answer}))
    check(3, {"state": "review-needed", "scenario": "symbols", "changes": []},
          "--proposal", save("symbols", symbols))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = {"reference": [*node, HERE / "check.mjs"]}
    if args.native:
        cli = SCRATCH / "target/debug/blasto"
        if not cli.is_file():
            parser.error("--native requires .scratch/target/debug/blasto")
        checkers["native"] = [cli, "spec", "check"]

    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job-166-") as directory:
        replay(Path(directory), checkers)
    print("Checked " + " and ".join(checkers) + ".")
    print(f"With a symbol, {MINIMUM} characters passed and {MINIMUM - 1} failed in the fixture.")
    print("Both off-by-one mistakes were detected. A nonadjacent length was invalid.")
    print("Is a symbol required? This stays open (review-needed, exit 3).")


if __name__ == "__main__":
    main()
