"""Replay a synthetic tip split with python3 -I spec/job_110.py.

Add --native to check the same files with .scratch/target/debug/blasto.
"""

import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parent / ".scratch"
CENTS = {"min": 0, "max": 600, "unit": "cents"}
DINER = {"min": 1, "max": 3, "unit": "id"}
INTERFACE = {
    "version": 4, "operation": "tip.split.v1", "revision": 1,
    "state": {
        "diners": {"min": 1, "max": 3, "unit": "people"},
        "share_1": CENTS, "share_2": CENTS, "share_3": CENTS,
    },
    "actions": {"add": {"diner": DINER}, "remove": {"diner": DINER}},
    "output": CENTS,
}
ADD = {"action": "add", "inputs": {"diner": 3}}
REMOVE = {"action": "remove", "inputs": {"diner": 3}}


def split(diners, first, second, third):
    return {"diners": diners, "share_1": first, "share_2": second, "share_3": third}


# Six dollars divides evenly both ways. An absent diner has a zero share.
START = split(2, 300, 300, 0)
FLOW = {
    **INTERFACE,
    "purpose": "Show each diner's share of a fixed tip.",
    "examples": [{
        "id": "table", "rule": "Restore the original shares when the third diner leaves.",
        "initial": START, "expected": 600,
        "steps": [
            {**ADD, "state": split(3, 200, 200, 200), "expected": 600},
            {**REMOVE, "state": START, "expected": 600},
        ],
    }],
}


def replay(work, native):
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = [[*node, HERE / "check.mjs"]]
    if native:
        cli = SCRATCH / "target/debug/blasto"
        if not cli.is_file():
            sys.exit("Native comparison requires .scratch/target/debug/blasto.")
        checkers.append([cli, "spec", "check"])

    def save(name, value):
        path = work / name
        path.write_text(json.dumps(value), encoding="utf-8")
        return path

    flow = save("flow.json", FLOW)

    def check(code, expected, *args):
        for checker in checkers:
            result = subprocess.run([*checker, flow, *args], capture_output=True, text=True, timeout=5)
            if result.returncode != code or result.stderr:
                raise AssertionError(f"{checker} expected exit {code}, got {result.returncode} "
                                     f"{result.stdout} {result.stderr}")
            reply = json.loads(result.stdout)
            if json.dumps(reply, sort_keys=True) != json.dumps(expected, sort_keys=True):
                raise AssertionError(f"{checker} expected {expected}, got {reply}")

    case = {"id": "table", "initial": START, "steps": [ADD, REMOVE]}
    check(0, {**INTERFACE, "cases": [case]}, "--plan")

    # Keep the synthetic observations separate from the answers in FLOW.
    def report(name, final, diner=3):
        row = {
            "id": "table", "initial": split(2, 300, 300, 0), "actual": 600,
            "steps": [
                {**ADD, "state": split(3, 200, 200, 200), "actual": 600},
                {"action": "remove", "inputs": {"diner": diner}, "state": final, "actual": 600},
            ],
        }
        path = save(name, {**INTERFACE, "target": "synthetic", "results": [row]})
        return "--results", path, "--target", "synthetic"

    check(0, {"state": "examples-match", "target": "synthetic", "examples": 1},
          *report("restored.json", split(2, 300, 300, 0)))
    print("Shares in cents went from 300/300 to 200/200/200 and back to 300/300 (exit 0).")

    # First change just one share. Then move a cent so even the sum stays correct.
    for second in (300, 301):
        wrong = split(2, 299, second, 0)
        difference = {
            "id": "table", "step": 2, **REMOVE,
            "expected": {"state": START, "output": 600},
            "actual": {"state": wrong, "output": 600},
        }
        check(4, {"state": "mismatch", "target": "synthetic", "mismatches": [difference]},
              *report(f"wrong-{second}.json", wrong))
        print(f"Step 2 (remove) flagged 299/{second} instead of 300/300 with total 600 (exit 4).")

    missing = split(2, 300, 300, 0)
    del missing["share_1"]
    check(1, {"state": "invalid", "message": "Check fields in table step 2."},
          *report("missing.json", missing))
    check(1, {"state": "invalid", "message": "Different action or inputs for table step 2."},
          *report("stale.json", split(2, 300, 300, 0), diner=2))
    print("Missing share and removal of a different diner were invalid (exit 1).")
    print("Reference and native agreed." if native else "Reference only.")


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--native"]):
        sys.exit("Usage: python3 -I spec/job_110.py [--native]")
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job-110-") as directory:
        replay(Path(directory), "--native" in sys.argv)
