"""Replay a synthetic seating chart with python3 -I spec/job_186.py.

Add --native to compare .scratch/target/debug/blasto with the Node reference.
Each call takes its own starting chart. Grouping checks the saved observations,
without assuming that a live app passes state between calls.
"""

import json
import subprocess
import sys
from itertools import permutations
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"
TARGET = "synthetic"
CHART = {"min": 0, "max": 7, "unit": "seat_mask"}
SEAT = {"min": 1, "max": 3, "unit": "seat_number"}

# Seats A, B, C are numbered 1, 2, 3 and have mask values 1, 2, 4 respectively.
# The printed marks use the same encoding. A head count cannot distinguish them.
RULES = {
    "reserve": [
        ("move", "Reserve C and keep A.", {"chart": 1, "seat": 3}, 5),
        ("undo", "Reserve A and keep B.", {"chart": 2, "seat": 1}, 3),
    ],
    "cancel": [
        ("move", "Release A and keep C.", {"chart": 5, "seat": 1}, 4),
        ("undo", "Release A and keep B.", {"chart": 3, "seat": 1}, 2),
    ],
    "print": [
        ("move", "Mark only C on the printout.", {"chart": 4}, 4),
        ("undo", "Mark only B on the printout.", {"chart": 2}, 2),
    ],
}


def trace(name, start, reserve, booked, cancel, remaining, printed):
    return {
        "reserve": dict(id=name, inputs=dict(chart=start, seat=reserve), actual=booked),
        "cancel": dict(id=name, inputs=dict(chart=booked, seat=cancel), actual=remaining),
        "print": dict(id=name, inputs=dict(chart=remaining), actual=printed),
    }


# Saved synthetic calls in reverse example order. Each observed chart feeds
# the next call, independently of the expectations in RULES.
TRACES = [
    trace("undo", start=2, reserve=1, booked=3, cancel=1, remaining=2, printed=2),
    trace("move", start=1, reserve=3, booked=5, cancel=1, remaining=4, printed=4),
]


def checkers(native):
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = [[*node, SPEC / "check.mjs"]]
    if native:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            sys.exit("Native comparison requires .scratch/target/debug/blasto.")
        commands.append([binary, "spec", "check"])
    return commands


def require_equal(actual, expected, message):
    # Compare JSON types too. Python otherwise accepts true for 1.
    if json.dumps(actual, sort_keys=True) != json.dumps(expected, sort_keys=True):
        raise AssertionError(message)


def replay(commands, folder):
    def save(name, data):
        path = folder / f"{name}.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def check(code, args):
        replies = []
        for command in commands:
            result = subprocess.run([*command, *args, "--json"], capture_output=True, timeout=5)
            if result.returncode != code or result.stderr:
                raise AssertionError(f"{command[0]} exited {result.returncode}, expected {code} and no stderr")
            replies.append(json.loads(result.stdout))
        require_equal(replies[0], replies[-1], "Reference and native replies differ")
        return replies[0]

    def draft(action):
        examples = [dict(id=name, rule=rule, inputs=inputs, expected=answer)
                    for name, rule, inputs, answer in RULES[action]]
        ids = [row["id"] for row in examples]
        inputs = {"chart": CHART} if action == "print" else {"chart": CHART, "seat": SEAT}
        header = dict(version=2, operation=f"seating.{action}.v1", revision=1, inputs=inputs, output=CHART)
        path = save(action, dict(header, purpose=f"Check {action} on a three-seat chart.", examples=examples))
        return path, header, ids

    drafts = {action: draft(action) for action in RULES}

    def separately(action, variant):
        path, header, ids = drafts[action]
        args = [path]
        item = dict(file="valid", operation=header["operation"], revision=1, passed=[], failed=[], skipped=[])
        if variant == "omit":
            require_equal(check(0, args), dict(state="valid", examples=len(ids)), f"Invalid {action} draft")
            return args, dict(item, report="skipped", skipped=ids)

        rows = [dict(trace[action]) for trace in TRACES]
        if variant in ("wrong", "stale"):
            rows[0]["actual"] = rows[1]["actual"]  # Wrong seats, correct head count.
        if variant == "stale":
            rows[1]["inputs"] = dict(rows[1]["inputs"], chart=0)
        if variant == "malformed":
            rows[1]["inputs"] = dict(rows[1]["inputs"], chart=True)
        report = save(f"{action}-{variant}", dict(header, target=TARGET, results=rows))
        args.extend(["--results", report, "--target", TARGET])
        code = {"ok": 0, "wrong": 4, "stale": 1, "malformed": 1}[variant]
        single = check(code, args)
        item.update(target=TARGET, report=single["state"])
        if code == 1:
            if single["state"] != "invalid" or set(single) != {"state", "message"}:
                raise AssertionError(f"Unexpected result for {variant} {action} report")
            return args, dict(item, skipped=ids, message="Check this report separately with --results and --target.")
        expected = (dict(state="mismatch", target=TARGET, failed=["undo"]) if variant == "wrong"
                    else dict(state="examples-match", target=TARGET, examples=len(ids)))
        require_equal(single, expected, f"Unexpected {action} result for {variant}")
        failed = single.get("failed", [])
        return args, dict(item, passed=[name for name in ids if name not in failed], failed=failed)

    # Pin the overall outcome independently, then compare every grouped entry
    # with its individual result in command order.
    def together(code, state, reserve, cancel, printout):
        for order in permutations((reserve, cancel, printout)):
            args = []
            for rule, _ in order:
                if args:
                    args.append("--also")
                args.extend(rule)
            expected = dict(version=1, state=state, checks=[item for _, item in order])
            require_equal(check(code, args), expected, f"Grouped {state} differs from individual checks")

    reserve, cancel, printout = (separately(action, "ok") for action in RULES)
    together(0, "examples-match", reserve, cancel, printout)
    together(2, "partial", reserve, separately("cancel", "omit"), printout)
    wrong_reserve, wrong_cancel, wrong_print = (separately(action, "wrong") for action in RULES)
    together(4, "mismatch", wrong_reserve, cancel, printout)
    together(4, "mismatch", reserve, wrong_cancel, printout)
    together(4, "mismatch", reserve, cancel, wrong_print)
    together(1, "invalid", separately("reserve", "malformed"), cancel, printout)
    together(1, "invalid", wrong_reserve, separately("cancel", "stale"), wrong_print)


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--native"]):
        sys.exit("Usage: python3 -I spec/job_186.py [--native]")
    commands = checkers("--native" in sys.argv)
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job_186-") as folder:
        replay(commands, Path(folder))
    print("Reserve, cancel and print agreed separately and in all six group orders.")
    print("Checked matches, an omitted report, wrong seats, malformed and stale inputs.")
    print("Native and reference agreed." if len(commands) == 2 else "Reference only. Native skipped.")
