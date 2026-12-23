"""Run with python3 -I -B spec/job_126.py. Set BLASTO_SPEC_TEST_CLI to a local
Blasto build to check the same fixtures with the native checker too.
"""

import json
import os
import subprocess
from datetime import date
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
INTERFACE = {
    "version": 2,
    "operation": "booking.date-valid.v1",
    "revision": 1,
    "inputs": {
        "year": {"min": 1, "max": 9999, "unit": "year"},
        "month": {"min": 1, "max": 12, "unit": "month"},
        "day": {"min": 1, "max": 31, "unit": "day"},
    },
    "output": {"min": 0, "max": 1, "unit": "accepted"},
}

# Keep the three decisions independent of the calendar used for measurement.
EXAMPLES = [
    {
        "id": f"feb-{year}",
        "inputs": {"year": year, "month": 2, "day": 29},
        "expected": expected,
        "rule": rule,
    }
    for year, expected, rule in [
        (1900, 0, "Reject February 29. The year 1900 is divisible by 100 but not by 400."),
        (2000, 1, "Accept February 29. The year 2000 is divisible by 400."),
        (2024, 1, "Accept February 29. The year 2024 is divisible by 4 and is not a century year."),
    ]
]


def valid_date(year, month, day):
    try:
        date(year, month, day)
    except ValueError:
        return 0
    return 1


def checkers():
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    yield "reference", [*node, ROOT / "spec/check.mjs"]
    if cli := os.environ.get("BLASTO_SPEC_TEST_CLI"):
        binary = Path(cli).resolve()
        if not binary.is_relative_to(ROOT):
            raise ValueError("Use a Blasto build in this checkout.")
        yield "native", [binary, "spec", "check"]


def exercise(work):
    def save(name, data):
        path = work / f"{name}.json"
        with path.open("x", encoding="utf-8") as file:
            json.dump(data, file)
        return path

    spec = save("booking", {
        **INTERFACE,
        "purpose": "Check whether February 29 exists in each of three Gregorian booking years.",
        "examples": EXAMPLES,
    })
    commands = dict(checkers())

    def check(code, expected, *args):
        for name, command in commands.items():
            run = subprocess.run([*command, spec, *args, "--json"], capture_output=True, timeout=5)
            if run.returncode != code or run.stderr or json.loads(run.stdout) != expected:
                raise AssertionError(f"{name} {args} expected exit {code} and {expected}, got {run}")

    cases = [{"id": row["id"], "inputs": row["inputs"]} for row in EXAMPLES]
    check(0, {**INTERFACE, "cases": cases}, "--plan")
    results = [{**case, "actual": valid_date(**case["inputs"])} for case in cases]

    def replay(label, rows, code, expected):
        report = save(label, {**INTERFACE, "target": "python", "results": rows})
        check(code, expected, "--results", report, "--target", "python")

    replay("calendar", results, 0, {"state": "examples-match", "target": "python", "examples": 3})
    for i, row in enumerate(results):
        wrong = results.copy()
        wrong[i] = {**row, "actual": 1 - row["actual"]}
        replay(row["id"], wrong, 4, {"state": "mismatch", "target": "python", "failed": [row["id"]]})

    # A rejected booking is a measured zero. A report for another day is invalid.
    last = results[-1]
    for day, message in [
        (28, "Different inputs for example feb-2024. Report used day=28, spec requires day=29."),
        (32, "day needs a whole number from 1 to 31."),
    ]:
        changed = {**last, "inputs": {**last["inputs"], "day": day}}
        replay(f"day-{day}", [*results[:-1], changed], 1, {"state": "invalid", "message": message})

    for row in results:
        print(f'{row["inputs"]["year"]}-02-29', "accepted" if row["actual"] else "rejected")
    print("Native and reference agree." if "native" in commands else "Reference only. Native skipped.")


if __name__ == "__main__":
    scratch = ROOT / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job_126-") as directory:
        exercise(Path(directory))
