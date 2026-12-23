"""Run the cart boundary example with python3 -I spec/job_058.py."""

import json
import subprocess
import sys
from pathlib import Path


def measure(plan):
    return subprocess.run(
        [sys.executable, "-I", Path(__file__).with_name("measure.py")],
        input=json.dumps(plan).encode(), capture_output=True, timeout=5,
    )


def main():
    cart = json.loads(Path(__file__).with_name("cart-flow.blastospec").read_bytes())
    fields = ("version", "operation", "revision", "state", "actions", "output")
    interface = {key: cart[key] for key in fields}
    empty = {"price": 1000, "quantity": 0}
    full = {"price": 1000, "quantity": 10}
    add = {"action": "add", "inputs": {"count": 10}}
    remove = {"action": "remove", "inputs": {"count": 10}}
    fill = {"id": "fill", "initial": empty, "steps": [add, remove]}
    start_full = {"id": "start-full", "initial": full, "steps": [remove]}
    plan = {**interface, "cases": [fill, start_full]}

    valid = measure(plan)
    valid.check_returncode()
    removed = {**remove, "state": empty, "actual": 0}
    results = [
        {**fill, "actual": 0, "steps": [{**add, "state": full, "actual": 10000}, removed]},
        {**start_full, "actual": 10000, "steps": [removed]},
    ]
    expected = {**interface, "target": "python", "results": results}
    report = json.loads(valid.stdout)
    report["results"].sort(key=lambda row: row["id"])
    # Compare JSON types too. Python alone considers False equal to zero.
    if json.dumps(report, sort_keys=True) != json.dumps(expected, sort_keys=True):
        sys.exit("Expected ten items at 10000 cents and zero items at zero cents after removal.")

    # Only the final action changes. Even the completed first case must be withheld.
    start_full["steps"].append({"action": "remove", "inputs": {"count": 1}})
    late = measure(plan)
    if late.returncode != 1 or late.stdout:
        sys.exit("Removing one item from zero must exit 1 with empty stdout.")
    if late.stderr.strip() != b"Check the case inputs or state.":
        sys.exit("Expected the Python runner to reject the out-of-range quantity.")
    print("Ten items at 1000 cents totaled 10000 cents. Removing ten left zero. "
          "The extra removal suppressed the entire Python report.")


if __name__ == "__main__":
    main()
