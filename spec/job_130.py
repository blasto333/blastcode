"""Replay one synthetic booking report with python3 -I spec/job_130.py (Python 3.11+).

Exit 1 reports both invalid bookings. Exit 2 means the replay failed.
Add --native .scratch/target/debug/blasto to compare the local CLI with Node.
"""

import argparse
import json
import subprocess
import sys
from datetime import date
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
DAY = {"min": 10000101, "max": 99991231, "unit": "yyyymmdd"}
INTERFACE = {
    "version": 2, "operation": "booking.days.v1", "revision": 1,
    "inputs": {"start": DAY, "end": DAY},
    "output": {"min": 0, "max": 4294967295, "unit": "days"},
}
SPEC = {
    **INTERFACE, "purpose": "Replay synthetic booking dates.",
    "examples": [
        {"id": "weekend", "rule": "Weekend stay.",
         "inputs": {"start": 20240510, "end": 20240512}, "expected": 2},
        {"id": "summer", "rule": "Summer stay.",
         "inputs": {"start": 20240611, "end": 20240618}, "expected": 7},
        {"id": "winter", "rule": "Stay ending on leap day.",
         "inputs": {"start": 20240228, "end": 20240229}, "expected": 1},
    ],
}


def date_errors(rows):
    # Spec checks unsigned integers and exact inputs. Calendar checks are local.
    errors = []
    for row in rows:
        dates = {}
        for field in ("start", "end"):
            value = row["inputs"][field]
            try:
                dates[field] = date.fromisoformat(str(value))
            except ValueError:
                errors.append({"id": row["id"], "input": field, "reason": "invalid day"})
        if len(dates) == 2 and dates["end"] < dates["start"]:
            errors.append({"id": row["id"], "reason": "reversed dates"})
    return errors


def replay(folder, native):
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = [[*node, ROOT / "spec/check.mjs"]]
    if native:
        binary = native.resolve()
        if not binary.is_relative_to(ROOT):
            raise RuntimeError("Use a build in this checkout.")
        commands.append([binary, "spec", "check"])

    draft = folder / "booking.json"
    draft.write_text(json.dumps(SPEC), encoding="utf-8")

    def check(name, rows, code, state):
        path = folder / name
        report = {**INTERFACE, "target": "synthetic", "results": rows}
        path.write_text(json.dumps(report), encoding="utf-8")
        args = [draft, "--results", path, "--target", "synthetic", "--json"]
        reference = None
        for command in commands:
            result = subprocess.run([*command, *args], capture_output=True, timeout=5)
            if result.returncode != code or result.stderr:
                raise RuntimeError("Unexpected checker exit or diagnostics.")
            reply = json.loads(result.stdout)
            if reply["state"] != state:
                raise RuntimeError("Unexpected checker state.")
            if reference is not None and reply != reference:
                raise RuntimeError("Native and reference disagree.")
            reference = reply
        return date_errors(report["results"])

    # Saved observations are independent of the examples' expected answers.
    rows = [
        {"id": "weekend", "inputs": {"start": 20240510, "end": 20240512}, "actual": 2},
        {"id": "summer", "inputs": {"start": 20240611, "end": 20240618}, "actual": 7},
        {"id": "winter", "inputs": {"start": 20240228, "end": 20240229}, "actual": 1},
    ]
    if check("control.json", rows, 0, "examples-match"):
        raise RuntimeError("Valid booking dates were rejected.")

    # Keep the valid first row and all saved counts. Publish only the input errors.
    rows[1]["inputs"] = {"start": 20240618, "end": 20240611}
    rows[2]["inputs"]["end"] = 20240230
    errors = check("combined.json", rows, 1, "invalid")
    if errors != [
        {"id": "summer", "reason": "reversed dates"},
        {"id": "winter", "input": "end", "reason": "invalid day"},
    ]:
        raise RuntimeError("Expected both booking errors.")
    return {"state": "invalid", "errors": errors}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path)
    args = parser.parse_args()
    scratch = ROOT / ".scratch"
    try:
        scratch.mkdir(exist_ok=True)
        with TemporaryDirectory(dir=scratch, prefix="job-130-") as directory:
            summary = replay(Path(directory), args.native)
    except RuntimeError as error:
        parser.exit(2, f"{error}\n")
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError):
        parser.exit(2, "Could not verify the booking replay.\n")
    print(json.dumps(summary))
    sys.exit(1)
