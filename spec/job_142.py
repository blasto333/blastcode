"""Run python3 -I spec/job_142.py to check adjacent duplicate removal and sorting.

Add --native to compare .scratch/target/debug/blasto with the Node reference.
"""

import json
import subprocess
import sys
from copy import deepcopy
from itertools import groupby
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"
START = [10, 10, 2, 2, 2, 10, 3, 2]
SLOTS = [f"item{i}" for i in range(len(START))]
EXPECTED = {"dedup-sort": [2, 2, 3, 10, 10], "sort-dedup": [2, 3, 10]}


def state(items):
    # Spec v4 has integer fields. Zero pads unused slots, and the output is the length.
    return dict(zip(SLOTS, items + [0] * (len(SLOTS) - len(items)), strict=True))


def example(name, rule, steps):
    return {
        "id": name, "rule": rule, "initial": state(START), "expected": len(START),
        "steps": [{"action": action, "inputs": {}, "state": state(items), "expected": len(items)}
                  for action, items in steps],
    }


def measure(case):
    # Work only from the plan, starting each order with a fresh list.
    items = [case["initial"][slot] for slot in SLOTS]
    steps = []
    for call in case["steps"]:
        if call["action"] == "dedup":
            items = [value for value, _ in groupby(items)]
        elif call["action"] == "sort":
            items = sorted(items)
        else:
            raise ValueError("Unknown list action")
        steps.append({**call, "state": state(items), "actual": len(items)})
    return {**case, "actual": len(case["initial"]), "steps": steps}


def exercise(work, checkers):
    def save(name, data):
        path = work / name
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    draft = save("list.json", {
        "version": 4, "operation": "list.runs.v1", "revision": 1,
        "purpose": "Keep one item per consecutive run before or after sorting numerically.",
        "state": {slot: {"min": 0, "max": 10, "unit": "value"} for slot in SLOTS},
        "actions": {"dedup": {}, "sort": {}},
        "output": {"min": 0, "max": len(START), "unit": "items"},
        "examples": [
            example("dedup-sort", "Collapse runs first. Separated repeats survive sorting.", [
                ("dedup", [10, 2, 10, 3, 2]), ("sort", EXPECTED["dedup-sort"]),
            ]),
            example("sort-dedup", "Sort first so each value forms a single run.", [
                ("sort", [2, 2, 2, 2, 3, 10, 10, 10]), ("dedup", EXPECTED["sort-dedup"]),
            ]),
        ],
    })

    def check(code, *args):
        replies = []
        for checker in checkers:
            run = subprocess.run([*checker, draft, *args], capture_output=True, text=True, timeout=5)
            if run.returncode != code or run.stderr:
                raise AssertionError(f"{checker} expected exit {code}, got {run.returncode}\n"
                                     f"{run.stderr}{run.stdout}")
            replies.append(json.loads(run.stdout))
        if replies[0] != replies[-1]:
            raise AssertionError(f"Reference and native disagree: {replies}")
        return replies[0]

    plan = check(0, "--plan")
    first, second = map(measure, plan.pop("cases"))

    def replay(name, rows, code, expected):
        report = save(name, {**plan, "target": "python", "results": rows})
        reply = check(code, "--results", report, "--target", "python")
        if reply != expected:
            raise AssertionError(f"{name}: expected {expected}, got {reply}")

    def wrong_answers(name, replacements):
        rows = deepcopy([first, second])
        mismatches = []
        for row in rows:
            key = row["id"]
            if key not in replacements:
                continue
            correct, wrong = EXPECTED[key], replacements[key]
            final = row["steps"][-1]
            final.update(state=state(wrong), actual=len(wrong))
            mismatches.append({
                "id": key, "step": 2, "action": final["action"], "inputs": {},
                "expected": {"state": state(correct), "output": len(correct)},
                "actual": {"state": state(wrong), "output": len(wrong)},
            })
        replay(name, rows, 4, {"state": "mismatch", "target": "python", "mismatches": mismatches})

    # Reordering complete rows is harmless. Moving just their answers must fail both.
    replay("correct.json", [second, first], 0,
           {"state": "examples-match", "target": "python", "examples": 2})
    crossed = {"dedup-sort": EXPECTED["sort-dedup"], "sort-dedup": EXPECTED["dedup-sort"]}
    wrong_answers("crossed.json", crossed)
    for order, other_answer in crossed.items():
        wrong_answers(f"only-{order}.json", {order: other_answer})
    # Same length and values, but the wrong positions. Only sort-dedup should fail.
    wrong_answers("misordered.json", {"sort-dedup": [10, 2, 3]})

    # A complete history under the other ID is invalid even with both IDs present.
    replay("wrong-order.json", [{**first, "id": second["id"]}, {**second, "id": first["id"]}], 1,
           {"state": "invalid", "message": "Different action or inputs for sort-dedup step 1."})
    for order, items in EXPECTED.items():
        print(f"{START} → {order} → {items}")
    print("Reversed rows matched. Each crossed answer failed at step 2, alone and together.")
    print("Misplaced values failed only sort-dedup. Swapped IDs were invalid.")


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--native"]):
        sys.exit("Usage: python3 -I spec/job_142.py [--native]")
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = [[*node, SPEC / "check.mjs"]]
    if "--native" in sys.argv:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            sys.exit("The native check requires .scratch/target/debug/blasto.")
        commands.append([binary, "spec", "check"])
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job-142-") as directory:
        exercise(Path(directory), commands)
    print("Reference and native agreed." if len(commands) == 2 else "Reference only.")
