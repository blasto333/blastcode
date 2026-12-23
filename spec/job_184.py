"""Run python3 -I spec/job_184.py to replay synthetic unit-price reports.

Add --native to compare .scratch/target/debug/blasto with the Node reference.
"""

import argparse
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parent / ".scratch"
TIE, A, B = 0, 1, 2
CENTS = {"min": 0, "max": 65535, "unit": "cents"}
ITEMS = {"min": 1, "max": 65535, "unit": "items"}


def example(name, a_cents, a_items, b_cents, b_items, expected, rule):
    inputs = {"a_cents": a_cents, "a_items": a_items, "b_cents": b_cents, "b_items": b_items}
    return {"id": name, "rule": rule, "inputs": inputs, "expected": expected}


DRAFT = {
    "version": 2, "operation": "example.unit-price.v1", "revision": 1,
    "purpose": "Compare cost per item. Report 0 for a tie, 1 for cheaper A, 2 for cheaper B.",
    "inputs": {"a_cents": CENTS, "a_items": ITEMS, "b_cents": CENTS, "b_items": ITEMS},
    "output": {"min": 0, "max": 2, "unit": "comparison"},
    "examples": [
        example("equal", 100, 3, 300, 9, TIE, "Both packages cost exactly one dollar per three items."),
        example("swapped", 300, 9, 100, 3, TIE, "Reversing the packages preserves the tie."),
        example("more", 100, 3, 301, 9, A, "One extra cent for nine items makes A cheaper per item."),
        example("less", 100, 3, 299, 9, B, "One cent less for nine items makes B cheaper per item."),
    ],
}


def compare(a_cents, a_items, b_cents, b_items):
    for value, bounds in ((a_cents, CENTS), (b_cents, CENTS), (a_items, ITEMS), (b_items, ITEMS)):
        if type(value) is not int or not bounds["min"] <= value <= bounds["max"]:
            raise ValueError(f"Invalid {bounds['unit']} for a package")
    # Cross multiplication preserves fractional cents without rounding.
    left, right = a_cents * b_items, b_cents * a_items
    if left == right:
        return TIE
    return A if left < right else B


def replay(work, checkers):
    def save(name, data):
        path = work / name
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def check(code, *args):
        replies = []
        for checker in checkers:
            result = subprocess.run([*checker, *args], capture_output=True, text=True, timeout=15)
            if result.returncode != code or result.stderr:
                raise AssertionError(f"{checker} expected exit {code}, got {result.returncode}: "
                                     f"{result.stdout}{result.stderr}")
            replies.append(json.loads(result.stdout))
        if replies[0] != replies[-1]:
            raise AssertionError(f"Reference and native disagree: {replies}")
        return replies[0]

    draft = save("prices.json", DRAFT)
    plan = check(0, draft, "--plan")
    rows = [{**case, "actual": compare(**case["inputs"])} for case in plan.pop("cases")]

    def replay_rows(name, results, code):
        report = save(name, {**plan, "target": "python", "results": results})
        return check(code, draft, "--results", report, "--target", "python")

    match = replay_rows("exact.json", rows, 0)
    if match != {"state": "examples-match", "target": "python", "examples": len(DRAFT["examples"])}:
        raise AssertionError(match)

    # Keep the inputs and both close calls unchanged. Only misreport the tie.
    for winner in (A, B):
        wrong = [{**row, "actual": winner} if row["id"] == "equal" else row for row in rows]
        mismatch = replay_rows(f"winner-{winner}.json", wrong, 4)
        if mismatch != {"state": "mismatch", "target": "python", "failed": ["equal"]}:
            raise AssertionError(mismatch)

    # A different package can have the same unit price but invalidates the measurement.
    stale = {**rows[0], "inputs": {**rows[0]["inputs"], "a_cents": 200, "a_items": 6}}
    for name, bad_row in (("stale.json", stale), ("boolean.json", {**rows[0], "actual": False})):
        if replay_rows(name, [bad_row, *rows[1:]], 1)["state"] != "invalid":
            raise AssertionError(f"Expected an invalid report for {name}")
    first, *rest = DRAFT["examples"]
    empty = {**first, "inputs": {**first["inputs"], "a_items": 0}}
    bad = save("empty.json", {**DRAFT, "examples": [empty, *rest]})
    if check(1, bad, "--plan")["state"] != "invalid":
        raise AssertionError("A package must contain at least one item.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=15).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = [[*node, HERE / "check.mjs"]]
    if args.native:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            parser.error(f"Missing native checker at {binary}")
        checkers.append([binary, "spec", "check"])
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job-184-") as directory:
        replay(Path(directory), checkers)
    print("100 cents for 3 items and 300 cents for 9 items give a tie (0) in either order.")
    print("Reporting A (1) or B (2) as the winner failed only the tie. Both one-cent differences matched.")
    print("Zero items, stale package inputs and a boolean result were invalid.")
    print("Native and reference agreed." if args.native else "Reference only.")


if __name__ == "__main__":
    main()
