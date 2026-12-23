"""Check cart branches offline with python3 -I spec/job_062.py [--native PATH]."""

import argparse
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent


def branch(count):
    remaining = 3 - count
    return {
        "id": f"remove-{count}",
        "rule": f"Add three items and remove {count}.",
        "initial": {"price": 500, "quantity": 0},
        "expected": 0,
        "steps": [
            {"action": "add", "inputs": {"count": 3},
             "state": {"price": 500, "quantity": 3}, "expected": 1500},
            {"action": "remove", "inputs": {"count": count},
             "state": {"price": 500, "quantity": remaining}, "expected": 500 * remaining},
        ],
    }


def check(commands, path, status, *options):
    for index, command in enumerate(commands):
        result = subprocess.run([*command, path, *options], capture_output=True, text=True, timeout=5)
        if result.returncode != status or result.stderr:
            raise RuntimeError(f"{path.name} {command[0]} exited {result.returncode}: "
                               f"{result.stderr}{result.stdout}")
        reply = json.loads(result.stdout)
        if index == 0:
            reference = reply
        elif reply != reference:
            raise AssertionError(f"{path.name} native and reference replies differ")
    return reference


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, help="also compare a local blasto executable")
    native = parser.parse_args().native
    node = ["node"]
    if subprocess.check_output(["node", "--version"], text=True).startswith("v20."):
        node.append("--harmony-json-parse-with-source")
    commands = [[*node, SPEC / "check.mjs"]]
    if native:
        commands.append([native.resolve(), "spec", "check"])

    cart = json.loads((SPEC / "cart-flow.blastospec").read_text(encoding="utf-8"))
    scratch = SPEC.parent / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job-062-") as directory:
        directory = Path(directory)
        one, two = branch(1), branch(2)

        def fixtures(label):
            for first, second in [(one, two), (two, one)]:
                path = directory / f"{label}-{first['id']}-first.json"
                path.write_text(json.dumps({**cart, "examples": [first, second]}), encoding="utf-8")
                yield path

        for path in fixtures("valid"):
            reply = check(commands, path, 0)
            if reply != {"state": "valid", "examples": 2}:
                raise AssertionError(reply)
            plan = check(commands, path, 0, "--plan")
            report = path.with_suffix(".report.json")
            measured = subprocess.check_output(
                [sys.executable, "-I", SPEC / "measure.py"], input=json.dumps(plan).encode(), timeout=5
            )
            report.write_bytes(measured)
            reply = check(commands, path, 0, "--results", report, "--target", "python")
            if reply != {"state": "examples-match", "target": "python", "examples": 2}:
                raise AssertionError(reply)

        # Only the shared state changes. The quantity stays in range and the total stays 1500.
        two["steps"][0]["state"]["quantity"] = 4
        conflicts = [
            {"state": "invalid", "message": f"Conflicting expectations for {a} and {b} at step 1."}
            for a, b in [(one["id"], two["id"]), (two["id"], one["id"])]
        ]
        for path in fixtures("conflict"):
            for options in [(), ("--plan",)]:
                reply = check(commands, path, 1, *options)
                if reply not in conflicts:
                    raise AssertionError(reply)

    checked = "Reference and native" if native else "Reference only"
    print(f"{checked} — both branches matched and the step 1 conflict was rejected in both orders.")


if __name__ == "__main__":
    main()
