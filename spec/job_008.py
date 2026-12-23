"""Run with python3 -I spec/job_008.py from the repository root."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile


def run(command, *, plan=None, status=0):
    result = subprocess.run(command, capture_output=True,
                            input=None if plan is None else json.dumps(plan).encode())
    if result.returncode != status:
        raise SystemExit(f"{command} returned {result.returncode}, expected {status}: "
                         f"{result.stderr or result.stdout!r}")
    return result


def exercise(work, checker):
    flow = json.loads(Path("spec/class-flow.blastospec").read_text())
    flow["examples"].append({
        "id": "refill",
        "rule": "Fill the last seat, undo that arrival, then fill it again.",
        "initial": {"guests": 4},
        "expected": 1,
        "steps": [
            {"action": "check-in", "inputs": {}, "state": {"guests": 5}, "expected": 0},
            {"action": "undo", "inputs": {}, "state": {"guests": 4}, "expected": 1},
            {"action": "check-in", "inputs": {}, "state": {"guests": 5}, "expected": 0},
        ],
    })
    candidate = work / "flow.json"
    candidate.write_text(json.dumps(flow))
    plan = json.loads(run([*checker, candidate, "--plan"]).stdout)
    runner = [sys.executable, "-I", "spec/measure.py"]
    report = work / "python.json"
    report.write_bytes(run(runner, plan=plan).stdout)
    checked = run([*checker, candidate, "--results", report, "--target", "python"])
    if json.loads(checked.stdout) != {
        "state": "examples-match", "target": "python", "examples": len(flow["examples"])
    }:
        raise SystemExit("Unexpected workflow summary")

    # Fail after complete scenarios and a valid prefix of the last scenario.
    refill = next(case for case in plan["cases"] if case["id"] == "refill")
    refill["steps"].append({"action": "check-in", "inputs": {}})
    rejected = run(runner, plan=plan, status=1)
    if rejected.stdout or rejected.stderr.strip() != b"Check the case inputs or state.":
        raise SystemExit("Expected a state error with empty stdout")

    proposal = run([*checker, "spec/room.blastospec", "--proposal", "spec/room-proposal.json"],
                   status=3)
    if json.loads(proposal.stdout) != {"state": "review-needed", "scenario": "full", "changes": []}:
        raise SystemExit("Expected the full-room question to remain open")
    print("Guests 4, 5, 4, 5. Seats left 1, 0, 1, 0.")
    print("Sixth guest rejected with empty stdout. Teacher review still needed.")


if __name__ == "__main__":
    node = ["node"]
    if run(["node", "--version"]).stdout.startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    Path(".scratch").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=".scratch") as directory:
        exercise(Path(directory), [*node, "spec/check.mjs"])
