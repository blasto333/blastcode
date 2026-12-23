"""Replay synthetic receipts with python3 -I spec/job_122.py.

Only these fixtures use six-column ASCII labels padded on the right.
Totals use the fixed cent amounts in cart.blastospec. No historical prices are chosen.
The same checks run against .scratch/target/debug/blasto when built locally.
"""

import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"
NATIVE = SCRATCH / "target/debug/blasto"
TARGET = "synthetic-receipt"
IDS = ["three", "empty", "free"]

# Pin the saved receipt interface independently of the cart decision in cart.blastospec.
TOTAL = {
    "version": 2, "operation": "cart.total.v1", "revision": 1,
    "inputs": {
        "price": {"min": 0, "max": 65535, "unit": "cents"},
        "quantity": {"min": 0, "max": 65535, "unit": "items"},
    },
    "output": {"min": 0, "max": 4294967295, "unit": "cents"},
}
PADDING = {
    "version": 2, "operation": "receipt.label.padding.v1", "revision": 1,
    "inputs": {
        "length": {"min": 1, "max": 16, "unit": "columns"},
        "width": {"min": 1, "max": 16, "unit": "columns"},
    },
    "output": {"min": 0, "max": 16, "unit": "spaces"},
}
LABEL_SPEC = {
    **PADDING,
    "purpose": "Count trailing spaces in the sample receipt label field.",
    "examples": [
        {"id": "three", "rule": "Tea needs three spaces.",
         "inputs": {"length": 3, "width": 6}, "expected": 3},
        {"id": "empty", "rule": "Basket fits exactly.",
         "inputs": {"length": 6, "width": 6}, "expected": 0},
        {"id": "free", "rule": "Gift needs two spaces.",
         "inputs": {"length": 4, "width": 6}, "expected": 2},
    ],
}


def observations(tea_field, tea_cents, gift_width=6, gift_cents=0):
    # Saved label fields and totals from the same synthetic receipts.
    padding, totals = [], []
    for case, label, width, field, price, quantity, cents in [
        ("three", "Tea", 6, tea_field, 5, 3, tea_cents),
        ("empty", "Basket", 6, "Basket", 5, 0, 0),
        ("free", "Gift", gift_width, "Gift  ", 0, 3, gift_cents),
    ]:
        if field.rstrip(" ") != label:
            raise ValueError("Expected the label followed only by ASCII spaces.")
        padding.append(dict(id=case, inputs=dict(length=len(label), width=width),
                            actual=len(field) - len(label)))
        totals.append(dict(id=case, inputs=dict(price=price, quantity=quantity), actual=cents))
    return padding, totals


def expected(operation, status):
    item = dict(file="valid", operation=operation, revision=1, target=TARGET,
                report=status, passed=IDS, failed=[], skipped=[])
    if status == "mismatch":
        item.update(passed=["empty", "free"], failed=["three"])
    elif status == "invalid":
        item.update(passed=[], skipped=IDS,
                    message="Check this report separately with --results and --target.")
    return item


def exercise(work):
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = [[*node, SPEC / "check.mjs"]]
    if NATIVE.is_file():
        commands.append([NATIVE, "spec", "check"])

    def save(name, data):
        path = work / name
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    padding = save("padding.json", LABEL_SPEC)

    def entry(rule, header, rows, status):
        report = save(rule.stem + "-results.json", dict(header, target=TARGET, results=rows))
        args = [rule, "--results", report, "--target", TARGET]
        return args, expected(header["operation"], status)

    def replay(name, rows, pad_status, total_status, code):
        pad_rows, total_rows = rows
        labels = entry(padding, PADDING, pad_rows, pad_status)
        totals = entry(SPEC / "cart.blastospec", TOTAL, total_rows, total_status)
        state = {0: "examples-match", 4: "mismatch", 1: "invalid"}[code]
        for (first, a), (second, b) in [(totals, labels), (labels, totals)]:
            for command in commands:
                run = subprocess.run([*command, *first, "--also", *second, "--json"],
                                     capture_output=True, timeout=5)
                if run.stderr:
                    raise AssertionError(f"{command[0]} wrote unexpected diagnostics for {name}.")
                if run.returncode != code:
                    raise AssertionError(f"{name} expected exit {code}, got {run.returncode}.")
                summary = json.loads(run.stdout)
                if summary != dict(version=1, state=state, checks=[a, b]):
                    raise AssertionError(f"{command[0]} gave unexpected results for {name}.")
        print(f"{name} (exit {code}, both orders)")
        outcomes = {"examples-match": "passed", "mismatch": "failed", "invalid": "skipped"}
        for item in summary["checks"]:
            result = outcomes[item["report"]]
            print(f"  {item['operation']}  {result} {', '.join(item[result])}")

    match = "examples-match"
    replay("Correct receipt", observations("Tea   ", 15), match, match, 0)
    replay("Short padding", observations("Tea  ", 15), "mismatch", match, 4)
    replay("Excess padding", observations("Tea    ", 15), "mismatch", match, 4)
    replay("Wrong total", observations("Tea   ", 16), match, "mismatch", 4)
    replay("Both wrong", observations("Tea  ", 16), "mismatch", "mismatch", 4)
    # A late error invalidates its whole report. The other failure stays visible.
    replay("Stale width", observations("Tea  ", 16, gift_width=7), "invalid", "mismatch", 1)
    replay("Malformed total", observations("Tea  ", 16, gift_cents=False), "mismatch", "invalid", 1)
    print("Native and reference agree." if len(commands) == 2 else "Reference only. Native skipped.")


if __name__ == "__main__":
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="receipts-") as directory:
        exercise(Path(directory))
