"""Run python3 -I spec/job_179.py to check a synthetic histogram.

Only this fixture uses buckets 0 = [0, 10), 1 = [10, 20), 2 = [20, 30].
An internal edge starts the next bucket. The maximum stays in the last one.
With .scratch/target/debug/blasto present, replay both checkers side by side.
"""

from bisect import bisect_right
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / ".scratch"
EDGES = (0, 10, 20, 30)

# Record the expected buckets independently of the calculation.
EXPECTED = {
    0: 0, 1: 0, 9: 0,
    10: 1, 11: 1, 19: 1,
    20: 2, 21: 2, 29: 2, 30: 2,
}


def bucket(value):
    if type(value) is not int or not EDGES[0] <= value <= EDGES[-1]:
        raise ValueError("Expected a whole number from 0 through 30.")
    return bisect_right(EDGES[1:-1], value)


def checkers():
    node = ["node"]
    if subprocess.check_output([*node, "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = {"reference": [*node, ROOT / "spec/check.mjs"]}
    native = SCRATCH / "target/debug/blasto"
    if native.is_file():
        commands["native"] = [native, "spec", "check"]
    else:
        print("Native checker skipped. No .scratch/target/debug/blasto build.")
    return commands


def replay(folder, commands):
    interface = {
        "version": 2, "operation": "example.histogram.bucket.v1", "revision": 1,
        "inputs": {"value": {"min": 0, "max": 30, "unit": "points"}},
        "output": {"min": 0, "max": 2, "unit": "bucket"},
    }
    examples = [
        {"id": f"value-{value}", "inputs": {"value": value}, "expected": index,
         "rule": f"Assign the value {value} to bucket {index}."}
        for value, index in EXPECTED.items()
    ]
    spec = {
        **interface, "examples": examples,
        "purpose": "Assign points to bucket 0 [0, 10), bucket 1 [10, 20) or bucket 2 [20, 30].",
    }
    path = folder / "histogram.json"
    path.write_text(json.dumps(spec), encoding="utf-8")

    rows = {
        v: {"id": f"value-{v}", "inputs": {"value": v}, "actual": bucket(v)}
        for v in EXPECTED
    }

    def check(label, results, code, expected):
        report = folder / f"{label}.json"
        data = {**interface, "target": "python", "results": list(results.values())}
        report.write_text(json.dumps(data), encoding="utf-8")
        for name, command in commands.items():
            run = subprocess.run(
                [*command, path, "--results", report, "--target", "python", "--json"],
                capture_output=True, timeout=5,
            )
            if run.returncode != code or run.stderr or json.loads(run.stdout) != expected:
                raise AssertionError(
                    f"{name} {label} exited {run.returncode} with {run.stdout!r} {run.stderr!r}"
                )

    check("correct", rows, 0, {"state": "examples-match", "target": "python", "examples": len(rows)})

    # A wrong in-range bucket must fail just the affected edge, even at the two endpoints.
    for edge in EDGES:
        index = EXPECTED[edge]
        wrong = index - 1 if index > 0 else 1
        changed = {**rows, edge: dict(rows[edge], actual=wrong)}
        check(f"wrong-{edge}", changed, 4,
              {"state": "mismatch", "target": "python", "failed": [f"value-{edge}"]})

    # Substituting 29 still yields bucket 2 but leaves the upper boundary unmeasured.
    for value, message in [
        (29, "Different inputs for example value-30. Report used value=29, spec requires value=30."),
        (31, "value needs a whole number from 0 to 30."),
    ]:
        changed = {**rows, 30: dict(rows[30], inputs={"value": value})}
        check(f"invalid-{value}", changed, 1, {"state": "invalid", "message": message})

    print(f"{', '.join(commands)} checked {len(rows)} values and rejected "
          f"{len(EDGES)} wrong buckets and two invalid inputs.")
    for edge in EDGES:
        print(f"{edge} -> bucket {rows[edge]['actual']}")


if __name__ == "__main__":
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job_179-") as work:
        replay(Path(work), checkers())
