"""Swap the cents and website cart reports without separating them from their targets.

Run with python3 -I spec/job_052.py. Set BLASTO_SPEC_TEST_CLI to a local
build to compare the native checker with the Node reference on every call.
"""

import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
ROOT = SPEC.parent
SHARED = ["three", "empty", "free"]


def checkers():
    node = ["node"]
    if subprocess.check_output(["node", "--version"]).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")  # JSON reviver context in Node 20
    commands = [[*node, "check.mjs"]]
    if cli := os.environ.get("BLASTO_SPEC_TEST_CLI"):
        binary = Path(cli).resolve()
        if not binary.is_relative_to(ROOT):
            raise ValueError("Use a Blasto build in this checkout.")
        commands.append([binary, "spec", "check"])
    return commands


def main():
    commands = checkers()

    def check(code, *args):
        replies = []
        for command in commands:
            run = subprocess.run([*command, *args, "--json"], cwd=SPEC, capture_output=True, timeout=5)
            if run.returncode != code:
                raise RuntimeError(f"{Path(command[0]).name} exited {run.returncode}, expected {code}.")
            if run.stderr:
                raise RuntimeError("Unexpected checker diagnostics.")
            replies.append(json.loads(run.stdout))
        if replies[0] != replies[-1]:
            raise RuntimeError("Native and reference results differ.")
        return replies[0]

    cents = "cart.blastospec"
    dollars = "website/cart.blastospec"
    plans = {rule: check(0, rule, "--plan") for rule in (cents, dollars)}
    for rule, operation, unit, ids in [
        (cents, "cart.total.v1", "cents", SHARED),
        (dollars, "website.cart.total.v1", "dollars", [*SHARED, "four"]),
    ]:
        plan = plans[rule]
        header = plan["version"], plan["operation"], plan["revision"]
        units = plan["inputs"]["price"]["unit"], plan["output"]["unit"]
        if header != (2, operation, 1) or units != (unit, unit) or [c["id"] for c in plan["cases"]] != ids:
            raise ValueError("The cart examples have changed. Review the exercise.")
    if plans[cents]["cases"] != plans[dollars]["cases"][:len(SHARED)]:
        raise ValueError("The shared cart examples no longer have identical inputs.")

    def pairing(rule, report, *, valid):
        plan = plans[rule]
        ids = [case["id"] for case in plan["cases"]]
        path, target = report
        args = [rule, "--results", path, "--target", target]
        item = dict(operation=plan["operation"], revision=1, file="valid", target=target,
                    report="examples-match" if valid else "invalid",
                    passed=ids if valid else [], failed=[], skipped=[] if valid else ids)
        if valid:
            single = dict(state="examples-match", target=target, examples=len(ids))
        else:
            # Both targets still match their reports. Rejection starts at the operation.
            single = dict(state="invalid", message="Check the file version, operation and revision.")
            item["message"] = "Check this report separately with --results and --target."
        if check(0 if valid else 1, *args) != single:
            raise AssertionError(f"Unexpected individual result for {plan['operation']}.")
        return args, item

    def group(label, left, right):
        items = [left[1], right[1]]
        invalid = any(item["report"] == "invalid" for item in items)
        code, state = (1, "invalid") if invalid else (0, "examples-match")
        for (args, first), (other_args, second) in [(left, right), (right, left)]:
            result = check(code, *args, "--also", *other_args)
            if result != dict(version=1, state=state, checks=[first, second]):
                raise AssertionError(f"Unexpected grouped result for {label}.")
        print(f"{label} (both orders) — {state}, exit {code}")
        for item in items:
            status = "passed" if item["passed"] else "skipped"
            print(f"  {item['operation']} ({item['target']}) {status} {', '.join(item[status])}")

    scratch = ROOT / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="cart-") as directory:
        report = Path(directory) / "cents.json"
        report.write_bytes(subprocess.check_output(
            [sys.executable, "-I", "-B", "measure.py"], cwd=SPEC,
            input=json.dumps(plans[cents]).encode(), timeout=5))
        python = (report, "python")
        browser = ("website/cart-results.json", "blasto-browser")
        own_cents = pairing(cents, python, valid=True)
        own_dollars = pairing(dollars, browser, valid=True)
        group("Own reports", own_cents, own_dollars)
        swapped_cents = pairing(cents, browser, valid=False)
        swapped_dollars = pairing(dollars, python, valid=False)
        group("Swapped reports and targets", swapped_cents, swapped_dollars)
        group("Only cents restored", own_cents, swapped_dollars)
        group("Only dollars restored", swapped_cents, own_dollars)
    print("Native and reference agree." if len(commands) == 2 else "Node reference only.")


if __name__ == "__main__":
    main()
