"""Run python3 -I spec/job_068.py to replay a class report after an unused action changes.

Set BLASTO_SPEC_TEST_CLI to a local blasto binary to compare the native checker too.
"""

import json
import os
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent


def main():
    node = ["node"]
    if subprocess.check_output(["node", "--version"]).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = {"reference": [*node, SPEC / "check.mjs"]}
    if native := os.environ.get("BLASTO_SPEC_TEST_CLI"):
        checkers["native"] = [native, "spec", "check"]

    def check(status, *args, expected=None):
        for name, command in checkers.items():
            result = subprocess.run([*command, *args], capture_output=True, timeout=5)
            if result.returncode != status or result.stderr:
                raise RuntimeError(f"{name} expected exit {status}, got {result}")
            reply = json.loads(result.stdout)
            if expected is not None and reply != expected:
                raise RuntimeError(f"{name} expected {expected}, got {reply}")
            expected = reply
        return reply

    # The full class uses every action. Both copies use the same intact restart scenario.
    room = json.loads((SPEC / "class-flow.blastospec").read_bytes())
    (restart,) = (row for row in room["examples"] if row["id"] == "restart")
    if room["actions"]["undo"] != {} or any(step["action"] == "undo" for step in restart["steps"]):
        raise ValueError("Expected an unused, input-free undo action.")
    base = {**room, "examples": [restart]}
    actions = {**base["actions"], "undo": {"count": {"min": 1, "max": 5, "unit": "guests"}}}

    scratch = SPEC.parent / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job_068-") as work:
        baseline = Path(work) / "baseline.json"
        candidate = Path(work) / "candidate.json"
        report = Path(work) / "python.json"
        baseline.write_text(json.dumps(base), encoding="utf-8")
        plan = check(0, baseline, "--plan")
        report.write_bytes(subprocess.check_output(
            [sys.executable, "-I", SPEC / "measure.py"], input=json.dumps(plan).encode(), timeout=5,
        ))
        replay = ["--results", report, "--target", "python"]
        match = check(0, baseline, *replay, expected={
            "state": "examples-match", "target": "python", "examples": 1,
        })

        candidate.write_text(json.dumps({**base, "actions": actions}), encoding="utf-8")
        check(0, candidate, "--plan", expected={**plan, "actions": actions})
        review = check(3, candidate, "--against", baseline, expected={
            "state": "review-needed",
            "changes": ["Changed action undo from no inputs to count=1 through 5 guests."],
        })
        # Review takes precedence over replay. Only a separate check can expose a stale report.
        check(3, candidate, "--against", baseline, *replay, expected=review)
        invalid = check(1, candidate, *replay, expected={
            "state": "invalid", "message": "Check workflow version, operation, revision, ranges and actions.",
        })
        print(json.dumps({"checkers": list(checkers), "baseline": match, "review": review, "replay": invalid}))


if __name__ == "__main__":
    main()
