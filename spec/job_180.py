"""Run python3 -I spec/job_180.py to check both moving-average boundaries.

Add --native to replay the same reports with .scratch/target/debug/blasto.
"""

import argparse
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parent / ".scratch"


def moving_average(values, window):
    """Return one integer per complete window, truncating the mean toward zero."""
    if type(values) is not list or any(type(x) is not int for x in values):
        raise ValueError("Expected a list of integers.")
    if type(window) is not int or not 1 <= window <= len(values):
        raise ValueError("Window must be an integer from one through the list length.")

    result = []
    for start in range(len(values) - window + 1):
        total = sum(values[start:start + window])
        # Floor division on a negative total would round away from zero.
        magnitude = abs(total) // window
        result.append(-magnitude if total < 0 else magnitude)
    return result


def fixtures():
    # Spec v2 takes unsigned scalars. Add 2**31 to signed i32 values only
    # after averaging, with one observation per output position.
    bias = 1 << 31
    signed = {"min": 0, "max": 2**32 - 1, "unit": "offset-i32"}
    header = {
        "version": 2, "operation": "moving-average.v1", "revision": 1,
        "inputs": {
            "a": signed, "b": signed, "c": signed,
            "window": {"min": 1, "max": 3, "unit": "items"},
            "position": {"min": 1, "max": 3, "unit": "index"},
        },
        "output": signed,
    }
    examples, results = [], []
    for name, values, full in [
        ("negative", [-7, 0, 2], [-1]),  # -5 / 3
        ("positive", [7, 0, -2], [1]),   #  5 / 3
        ("near-zero", [-1, 1, -1], [0]),
        ("exact", [-6, -5, 2], [-3]),
    ]:
        samples = {key: x + bias for key, x in zip("abc", values, strict=True)}
        for size, window, expected in [("one", 1, values), ("full", len(values), full)]:
            actual = moving_average(values.copy(), window)
            # Python's list equality alone would accept False or 0.0 for zero.
            if actual != expected or any(type(x) is not int for x in actual):
                raise AssertionError(f"{name} window {window} expected {expected}, got {actual}")
            for i, (want, got) in enumerate(zip(expected, actual, strict=True), 1):
                inputs = {**samples, "window": window, "position": i}
                row = {"id": f"{name}-{size}-{i}", "inputs": inputs}
                examples.append({
                    **row, "rule": "Truncate the window mean toward zero.", "expected": want + bias,
                })
                results.append({**row, "actual": got + bias})
    draft = {**header, "purpose": "Check windows of one and the full list.", "examples": examples}
    return draft, {**header, "target": "python", "results": results}


def replay(work, native):
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = {"reference": [*node, HERE / "check.mjs"]}
    if native:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            raise SystemExit("Native comparison requires .scratch/target/debug/blasto.")
        checkers["native"] = [binary, "spec", "check"]

    draft, report = fixtures()
    spec = work / "spec.json"
    spec.write_text(json.dumps(draft), encoding="utf-8")
    rows = report["results"]

    def check(label, results, code, expected):
        path = work / f"{label}.json"
        path.write_text(json.dumps({**report, "results": results}), encoding="utf-8")
        for name, command in checkers.items():
            run = subprocess.run([*command, spec, "--results", path, "--target", "python"],
                                 capture_output=True, timeout=5)
            reply = json.loads(run.stdout)
            if run.returncode != code or reply != expected or run.stderr:
                raise AssertionError(f"{name} {label} exited {run.returncode} with {reply}")

    check("correct", rows, 0, {"state": "examples-match", "target": "python", "examples": 16})
    # Floor on -5/3 and nearest on 5/3 each miss the exact answer by one.
    errors = {"negative-full-1": -1, "positive-full-1": 1}
    wrong = [{**row, "actual": row["actual"] + errors.get(row["id"], 0)} for row in rows]
    check("rounded", wrong, 4, {"state": "mismatch", "target": "python", "failed": sorted(errors)})
    check("incomplete", rows[:-1], 1,
          {"state": "invalid", "message": "Provide exactly one result per example."})
    last = rows[-1]
    for window in (0, 4):
        stale = {**last, "inputs": {**last["inputs"], "window": window}}
        check(f"window-{window}", [*rows[:-1], stale], 1,
              {"state": "invalid", "message": "window needs a whole number from 1 to 3."})

    print("Window 1 preserved all 12 values in order. Full windows gave [-1], [1], [0], [-3].")
    print(f"Checked with {' and '.join(checkers)}. Both rounding errors failed. "
          "Missing results and windows 0 and 4 were invalid.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    args = parser.parse_args()
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job-180-") as directory:
        replay(Path(directory), args.native)
