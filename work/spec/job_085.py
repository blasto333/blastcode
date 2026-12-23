"""Check the plan size limit offline with python3 -I spec/job_085.py."""

import json
import subprocess
import sys
from pathlib import Path


HERE = Path(__file__).resolve().parent
LIMIT = 64 * 1024


def padded_plan(spec):
    # The version 1 room spec uses a version 2 plan. Keep answers out of stdin.
    plan = {
        "version": 2 if spec["version"] == 1 else spec["version"],
        "operation": spec["operation"],
        "revision": spec["revision"],
        "inputs": spec["inputs"],
        "output": spec["output"],
        "cases": [{"id": row["id"], "inputs": row["inputs"]} for row in spec["examples"]],
    }
    raw = json.dumps(plan, separators=(",", ":")).encode("utf-8")
    if len(raw) >= LIMIT:
        raise ValueError("The fixture needs room for space padding.")
    return raw.ljust(LIMIT, b" ")


def check_limit(fixture, saved_report, targets):
    at_limit = padded_plan(json.loads((HERE / fixture).read_bytes()))
    expected = json.loads((HERE / saved_report).read_bytes())
    for target in targets:
        command = [sys.executable, "-I", HERE / "measure.py"]
        if target == "sqlite":
            command.append("--sqlite")
        label = f"{fixture} ({target})"
        accepted = subprocess.run(command, input=at_limit, capture_output=True, timeout=5)
        if accepted.returncode != 0 or json.loads(accepted.stdout) != {**expected, "target": target}:
            raise AssertionError(f"{label} did not return the saved report at {LIMIT} bytes")

        # A single trailing space changes only the byte count. Even a newline on stdout fails.
        rejected = subprocess.run(command, input=at_limit + b" ", capture_output=True, timeout=5)
        if rejected.returncode != 1 or rejected.stdout != b"":
            raise AssertionError(f"{label} must exit 1 with empty stdout at {LIMIT + 1} bytes")
        print(f"{label} passed at {LIMIT} bytes and rejected {LIMIT + 1} bytes with empty stdout")


if __name__ == "__main__":
    check_limit("room.blastospec", "room-results-v2.json", ["python"])
    check_limit("catalog.blastospec", "catalog-results.json", ["python", "sqlite"])
