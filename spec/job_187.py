"""Run python3 -I spec/job_187.py [--native .scratch/target/debug/blasto]."""

import argparse
import json
import subprocess
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
OPTIONS = ("red", "blue", "gold")


def tally(votes):
    """Return every option tied for the lead, or only an invalid status."""
    counts = dict.fromkeys(OPTIONS, 0)
    for vote in votes:
        if vote not in OPTIONS:
            return {"state": "invalid"}
        counts[vote] += 1
    high = max(counts.values())
    leaders = [name for name in OPTIONS if high and counts[name] == high]
    return {"state": "valid", "counts": counts, "leaders": leaders}


def replay(work, checkers):
    # Each vote is a Spec v4 action. Keep the expected counts and leaders
    # independent of the snapshots measured by the Python helper.
    poll = [
        ("blue", (0, 1, 0), ["blue"]),
        ("red",  (1, 1, 0), ["red", "blue"]),
        ("gold", (1, 1, 1), ["red", "blue", "gold"]),
        ("red",  (2, 1, 1), ["red"]),
        ("gold", (2, 1, 2), ["red", "gold"]),
    ]
    votes, expected, observed = [], [], []
    for vote, totals, leaders in poll:
        votes.append(vote)
        result = tally(votes)
        counts = dict(zip(OPTIONS, totals, strict=True))
        if result != {"state": "valid", "counts": counts, "leaders": leaders}:
            raise AssertionError(f"Wrong tally after vote {len(votes)}.")
        call = {"action": vote, "inputs": {}}
        expected.append({**call, "state": counts, "expected": len(leaders)})
        observed.append({**call, "state": result["counts"], "actual": len(result["leaders"])})

    for position in range(len(votes)):
        invalid = votes.copy()
        invalid[position] = "green"
        if tally(invalid) != {"state": "invalid"}:
            raise AssertionError(f"Unknown option at position {position + 1} must invalidate the poll.")

    interface = {
        "version": 4, "operation": "poll.tally.v1", "revision": 1,
        "state": {name: {"min": 0, "max": len(votes), "unit": "votes"} for name in OPTIONS},
        "actions": {name: {} for name in OPTIONS},
        "output": {"min": 0, "max": len(OPTIONS), "unit": "leaders"},
    }
    start = {"id": "colors", "initial": dict.fromkeys(OPTIONS, 0)}
    draft = {
        **interface, "purpose": "Count votes and show how many options share the lead.",
        "examples": [{**start, "rule": "Keep every tied leader.", "expected": 0, "steps": expected}],
    }
    report = {**interface, "target": "python", "results": [{**start, "actual": 0, "steps": observed}]}

    def save(name, data):
        path = work / name
        with path.open("x", encoding="utf-8") as file:
            json.dump(data, file)
        return path

    def check(code, reply, *args):
        for name, command in checkers.items():
            run = subprocess.run([*command, *args], capture_output=True, timeout=5)
            if run.returncode != code or run.stderr or json.loads(run.stdout) != reply:
                raise AssertionError(f"{name} failed on {args[-1].name} (exit {run.returncode}).")

    spec = save("poll.json", draft)
    args = [spec, "--target", "python", "--results"]
    check(0, {"state": "examples-match", "target": "python", "examples": 1},
          *args, save("correct.json", report))

    broken = deepcopy(report)
    broken["results"][0]["steps"][1]["actual"] = 1
    tied = {"red": 1, "blue": 1, "gold": 0}
    mistake = {
        "id": "colors", "step": 2, "action": "red", "inputs": {},
        "expected": {"state": tied, "output": 2}, "actual": {"state": tied, "output": 1},
    }
    check(4, {"state": "mismatch", "target": "python", "mismatches": [mistake]},
          *args, save("broken-tie.json", broken))

    # A late unknown vote must suppress even an earlier mismatch and its counts.
    for label, original in [("correct", report), ("broken-tie", broken)]:
        invalid = deepcopy(original)
        invalid["results"][0]["steps"][-1]["action"] = "green"
        check(1, {"state": "invalid", "message": "Different action or inputs for colors step 5."},
              *args, save(f"unknown-{label}.json", invalid))
    unknown = deepcopy(draft)
    unknown["examples"][0]["steps"][-1]["action"] = "green"
    check(1, {"state": "invalid", "message": "Unknown action."}, save("unknown-option.json", unknown))


def main():
    parser = argparse.ArgumentParser(description="Check a synthetic three-option poll.")
    parser.add_argument("--native", type=Path, help="also run this local Blasto executable")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = {"reference": [*node, SPEC / "check.mjs"]}
    if args.native:
        checkers["native"] = [args.native.resolve(), "spec", "check"]
    scratch = SPEC.parent / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="poll-") as directory:
        replay(Path(directory), checkers)
    print("Two-way and three-way ties preserved. Unknown votes invalidated the entire tally.")
    print("Checked with " + " and ".join(checkers) + ".")


if __name__ == "__main__":
    main()
