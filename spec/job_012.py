"""Run python3 -I spec/job_012.py to check class comparison symmetry offline."""

import json
import subprocess
import sys
from itertools import product
from pathlib import Path
from tempfile import TemporaryDirectory

SPEC = Path(__file__).resolve().parent


def run(command, code=0, data=None):
    result = subprocess.run(command, input=data, text=True, capture_output=True)
    if result.returncode != code:
        raise AssertionError((command, result.returncode, result.stdout, result.stderr))
    return json.loads(result.stdout)


def save(path, data):
    path.write_text(json.dumps(data), encoding="utf-8")
    return path


def snapshot(guests, output):
    return {"state": {"guests": guests}, "output": output}


def check(work):
    node = ["node"]
    if subprocess.check_output(["node", "--version"], text=True).startswith("v20."):
        node.append("--harmony-json-parse-with-source")
    reference = [*node, SPEC / "check.mjs"]
    checkers = [reference]
    if len(sys.argv) == 2:
        checkers.append([sys.argv[1], "spec", "check"])

    rules = SPEC / "class-flow.blastospec"
    plan = save(work / "plan.json", run([*reference, rules, "--plan"]))
    python = run([sys.executable, "-I", SPEC / "measure.py"], data=plan.read_text())
    javascript = run([*node, SPEC / "workflow-runner.mjs", plan])

    def compare(left, right, code, expected):
        first = save(work / "first.json", left)
        second = save(work / "second.json", right)
        for checker in checkers:
            reply = run([*checker, rules, "--compare", left["target"], first,
                         right["target"], second], code)
            if code == 1:
                if reply.get("state") != "invalid" or "mismatches" in reply:
                    raise AssertionError(reply)
            elif reply != dict(expected, sourceTarget=left["target"], candidateTarget=right["target"]):
                raise AssertionError((reply, expected))

    compare(python, javascript, 0, {"state": "examples-match", "examples": 2})

    # Alter observations only. The second mistake ignores the first arrival after reset.
    morning = next(row for row in python["results"] if row["id"] == "morning")
    morning["actual"] = 4
    restart = next(row for row in javascript["results"] if row["id"] == "restart")
    restart["steps"][1].update(state={"guests": 0}, actual=5)
    differences = [
        {"id": "morning", "step": 0, "expected": snapshot(0, 5),
         "source": snapshot(0, 4), "candidate": snapshot(0, 5)},
        {"id": "restart", "step": 2, "action": "check-in", "inputs": {},
         "expected": snapshot(1, 4), "source": snapshot(1, 4), "candidate": snapshot(0, 5)},
    ]
    swapped = [dict(row, source=row["candidate"], candidate=row["source"]) for row in differences]
    # Vary each order independently to catch positional pairing and file-order output.
    original = rules
    copy = json.loads(original.read_text())
    copy["examples"].reverse()
    reversed_rules = save(work / "reversed.json", copy)

    def orders(report):
        return report, dict(report, results=report["results"][::-1])

    for rules, left, right in product((original, reversed_rules), orders(python), orders(javascript)):
        compare(left, right, 4, {"state": "mismatch", "mismatches": differences})
        compare(right, left, 4, {"state": "mismatch", "mismatches": swapped})

    restart["steps"][1]["action"] = "reset"
    compare(python, javascript, 1, None)
    compare(javascript, python, 1, None)
    print("Checked baseline, 16 comparisons and two invalid cases per checker. Checkers:", len(checkers))


if __name__ == "__main__":
    if len(sys.argv) > 2:
        sys.exit("Usage: python3 -I spec/job_012.py [path-to-blasto]")
    scratch = SPEC.parent / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job_012-") as directory:
        check(Path(directory))
