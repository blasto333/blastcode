"""Replay a synthetic leaderboard with python3 -I spec/job_138.py.

Add --native to check the same files with .scratch/target/debug/blasto too.
"""

import argparse
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"

# (player ID, points) in entry order. Player 42 entered before player 9.
ENTRIES = ((42, 80), (17, 60), (6, 100), (9, 80))
EXPECTED = (6, 42, 9, 17)
PLAYER = {"min": 1, "max": 99, "unit": "player-id"}
POINTS = {"min": 0, "max": 100, "unit": "points"}
INTERFACE = {
    "version": 2, "operation": "leaderboard.player.v1", "revision": 1,
    "inputs": {
        "position": {"min": 1, "max": len(ENTRIES), "unit": "position"},
        **{f"player-{i}": PLAYER for i in range(1, len(ENTRIES) + 1)},
        **{f"points-{i}": POINTS for i in range(1, len(ENTRIES) + 1)},
    },
    "output": PLAYER,
}


def case(position):
    # Spec matches rows by ID. Bind the displayed position to the measured inputs.
    inputs = {"position": position}
    for i, (player, points) in enumerate(ENTRIES, 1):
        inputs[f"player-{i}"] = player
        inputs[f"points-{i}"] = points
    return {"id": f"place-{position}", "inputs": inputs}


def report(target, order):
    return dict(INTERFACE, target=target, results=[
        dict(case(i), actual=player) for i, player in enumerate(order, 1)
    ])


def replay(work, checkers):
    spec = dict(INTERFACE, purpose="Find the player at each leaderboard position.", examples=[
        dict(case(i), rule="Higher scores come first. Keep entry order for equal scores.",
             expected=player) for i, player in enumerate(EXPECTED, 1)
    ])
    rules = work / "leaderboard.json"
    rules.write_text(json.dumps(spec), encoding="utf-8")
    before, after = work / "before.json", work / "after.json"

    def compare(label, source, candidate, code, expected=None):
        before.write_text(json.dumps(source), encoding="utf-8")
        after.write_text(json.dumps(candidate), encoding="utf-8")
        for name, command in checkers.items():
            run = subprocess.run([*command, rules, "--compare", "before", before, "after", after],
                                 capture_output=True, text=True, timeout=5)
            reply = json.loads(run.stdout)
            if code == 1:
                valid = (set(reply) == {"state", "message"} and reply["state"] == "invalid"
                         and isinstance(reply["message"], str) and reply["message"])
            else:
                wanted = dict(expected, sourceTarget="before", candidateTarget="after")
                valid = json.dumps(reply, sort_keys=True) == json.dumps(wanted, sort_keys=True)
            if run.returncode != code or not valid:
                raise AssertionError((name, label, run.returncode, reply, run.stderr))
            summary = reply["state"]
            for row in reply.get("mismatches", []):
                summary += (f" | {row['id']} expected {row['expected']}, "
                            f"before {row['source']}, after {row['candidate']}")
            print(f"{name} {label} (exit {code}) {summary}")

    source = report("before", (6, 42, 9, 17))
    candidate = report("after", (6, 42, 9, 17))
    match = {"state": "examples-match", "examples": 4}
    compare("stable", source, candidate, 0, match)
    reordered = dict(candidate, results=candidate["results"][::-1])
    compare("reversed report rows", source, reordered, 0, match)

    swapped = report("after", (6, 9, 42, 17))
    compare("swapped", source, swapped, 4, {"state": "mismatch", "mismatches": [
        dict(case(2), expected=42, source=42, candidate=9),
        dict(case(3), expected=9, source=9, candidate=42),
    ]})

    # Agreement between the reports cannot override the expected order.
    swapped_source = report("before", (6, 9, 42, 17))
    compare("shared swap", swapped_source, swapped, 4, {"state": "mismatch", "mismatches": [
        dict(case(2), expected=42, source=9, candidate=9),
        dict(case(3), expected=9, source=42, candidate=42),
    ]})

    # A stale final row must withhold even the earlier tie differences.
    swapped["results"][-1]["inputs"]["points-4"] = 79
    compare("stale score", source, swapped, 1)
    candidate["results"][-1]["id"] = "place-2"
    compare("duplicate result ID", source, candidate, 1)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], text=True, timeout=5).startswith("v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = {"reference": [*node, SPEC / "check.mjs"]}
    if args.native:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            parser.error(f"Missing native checker at {binary}")
        checkers["native"] = [binary, "spec", "check"]
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job_138-") as directory:
        replay(Path(directory), checkers)


if __name__ == "__main__":
    main()
