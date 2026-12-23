"""Run python3 -I spec/job_055.py. Set BLASTO_SPEC_TEST_CLI to compare a local build."""

import json
import os
import subprocess
import sys
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
STEPS = [
    # Action, guests present, seats left
    ("reset", 0, 5),
    ("reset", 0, 5),
    ("check-in", 1, 4),
    ("check-in", 2, 3),
]


def run(command, code=0, data=None):
    result = subprocess.run(command, input=data, stdout=subprocess.PIPE, text=True, timeout=5)
    if result.returncode != code:
        raise AssertionError(f"{command} expected exit {code}, got {result.returncode}: {result.stdout}")
    return json.loads(result.stdout)


def exercise(work):
    def save(name, value):
        path = work / name
        path.write_text(json.dumps(value), encoding="utf-8")
        return path

    # Reuse the class interface, keeping the synthetic scenario separate from owner decisions.
    room = json.loads((HERE / "class-flow.blastospec").read_text(encoding="utf-8"))
    room["examples"] = [{
        "id": "double-reset", "rule": "Reset twice, then check in two guests.",
        "initial": {"guests": 2}, "expected": 3,
        "steps": [{"action": action, "inputs": {}, "state": {"guests": guests}, "expected": seats}
                  for action, guests, seats in STEPS],
    }]
    draft = save("class.json", room)
    node = ["node"]
    # Node 20 needs this flag for the JSON number validation in data.mjs.
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    native = os.environ.get("BLASTO_SPEC_TEST_CLI")

    def check(code, *args):
        reply = run([*node, HERE / "check.mjs", draft, *args], code)
        if native:
            other = run([native, "spec", "check", draft, *args], code)
            if other != reply:
                raise AssertionError(f"Native and reference disagree: {other} vs {reply}")
        return reply

    plan = check(0, "--plan")
    python = run([sys.executable, "-I", HERE / "measure.py"], data=json.dumps(plan))
    javascript = run([*node, HERE / "workflow-runner.mjs", save("plan.json", plan)])
    for report in (python, javascript):
        row, = report["results"]
        observed = [(s["action"], s["state"]["guests"], s["actual"]) for s in row["steps"]]
        if (row["initial"], row["actual"]) != ({"guests": 2}, 3) or observed != STEPS:
            raise AssertionError(f"Unexpected {report['target']} observations: {row}")

    pair = ("--compare", "python", save("python.json", python), "javascript")
    match = check(0, *pair, save("javascript.json", javascript))
    if match["state"] != "examples-match" or match["examples"] != 1:
        raise AssertionError(match)

    # Change only the second display. Attendance and both later arrivals stay correct.
    wrong = deepcopy(javascript)
    steps = wrong["results"][0]["steps"]
    steps[1]["actual"] = 4
    bad = save("wrong.json", wrong)
    correct = {"state": {"guests": 0}, "output": 5}
    broken = {"state": {"guests": 0}, "output": 4}
    difference = {"id": "double-reset", "step": 2, "action": "reset", "inputs": {}, "expected": correct}
    single = check(4, "--results", bad, "--target", "javascript")
    both = check(4, *pair, bad)
    if single["state"] != "mismatch" or single["mismatches"] != [{**difference, "actual": broken}]:
        raise AssertionError(single)
    comparison = {**difference, "source": correct, "candidate": broken}
    if both["state"] != "mismatch" or both["mismatches"] != [comparison]:
        raise AssertionError(both)

    # Omitting the second reset leaves the same final counts but is a different history.
    del steps[1]
    invalid = check(1, *pair, save("incomplete.json", wrong))
    if invalid["state"] != "invalid" or "mismatches" in invalid:
        raise AssertionError(invalid)

    print("Python and JavaScript both reported 3 → 5 → 5 → 4 → 3 seats.")
    print("The altered report failed only at reset step 2 (4 instead of 5, exit 4).")
    print("Omitting the second reset made the report invalid (exit 1).")
    print("Native and reference agreed." if native else "Reference only. Native checker not configured.")


if __name__ == "__main__":
    scratch = HERE.parent / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job-055-") as directory:
        exercise(Path(directory))
