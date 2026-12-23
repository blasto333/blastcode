"""Run python3 -I spec/job_181.py. Set BLASTO_SPEC_TEST_CLI to check a local build too."""

import json
import os
import subprocess
from math import isqrt
from pathlib import Path
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
PRIME = {
    "version": 2,
    "operation": "math.is-prime.v1",
    "revision": 1,
    "purpose": "Return 1 for a prime number and 0 otherwise.",
    "inputs": {"n": {"min": 0, "max": 2, "unit": "integer"}},
    "output": {"min": 0, "max": 1, "unit": "flag"},
    "examples": [
        {"id": "zero", "inputs": {"n": 0}, "expected": 0, "rule": "A prime must be greater than one."},
        {"id": "one", "inputs": {"n": 1}, "expected": 0, "rule": "One has only one positive divisor."},
        {"id": "two", "inputs": {"n": 2}, "expected": 1, "rule": "Two is the smallest prime."},
    ],
}


def prime_flag(n):
    return int(n >= 2 and all(n % d != 0 for d in range(2, isqrt(n) + 1)))


def exercise(work):
    spec = work / "prime.json"
    report = work / "results.json"
    spec.write_text(json.dumps(PRIME), encoding="utf-8")
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    native = os.environ.get("BLASTO_SPEC_TEST_CLI")

    def check(code, *args):
        def run(*command):
            result = subprocess.run([*command, spec, *args], capture_output=True, timeout=5)
            if result.returncode != code or result.stderr:
                raise AssertionError(f"Expected exit {code} from {command}, got {result}")
            return json.loads(result.stdout)

        reference = run(*node, HERE / "check.mjs")
        if native:
            other = run(native, "spec", "check")
            if other != reference:
                raise AssertionError(f"Native and reference disagree: {other} vs {reference}")
        return reference

    # Measure only the arguments from the answer-free plan.
    plan = check(0, "--plan")
    cases = plan.pop("cases")
    rows = [{**case, "actual": prime_flag(case["inputs"]["n"])} for case in cases]

    def replay(results, code, **expected):
        saved = {**plan, "target": "python", "results": results}
        report.write_text(json.dumps(saved), encoding="utf-8")
        reply = check(code, "--results", report, "--target", "python")
        if reply != expected:
            raise AssertionError(f"Unexpected reply for {results}: {reply}")

    # Row order is immaterial. Flipping one flag must identify only that boundary.
    replay(rows[::-1], 0, state="examples-match", target="python", examples=3)
    for index, row in enumerate(rows):
        wrong = rows.copy()
        wrong[index] = {**row, "actual": 1 - row["actual"]}
        replay(wrong, 4, state="mismatch", target="python", failed=[row["id"]])

    # Equal flags for zero and one do not make their IDs interchangeable.
    zero, one, two = rows
    replay([zero, two], 1, state="invalid", message="Provide exactly one result per example.")
    repeated = [zero, {**one, "id": "zero"}, two]
    replay(repeated, 1, state="invalid", message="Unknown or repeated result ID.")
    swapped = [{**zero, "id": "one"}, {**one, "id": "zero"}, two]
    replay(swapped, 1, state="invalid",
           message="Different inputs for example one. Report used n=0, spec requires n=1.")
    outside = [zero, one, {**two, "inputs": {"n": 3}}]
    replay(outside, 1, state="invalid", message="n needs a whole number from 0 to 2.")

    print(json.dumps(rows))
    print("Native and reference agreed." if native else "Reference only. Native checker skipped.")


if __name__ == "__main__":
    scratch = HERE.parent / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job_181-") as directory:
        exercise(Path(directory))
