"""Run with python3 -I spec/job_032.py. Set BLASTO_SPEC_TEST_CLI to also check a local build."""

import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
MAXIMUM = {"price": 65535, "quantity": 65535}
TOTAL = 4294836225


def run(command, status=0, data=b""):
    result = subprocess.run(command, input=data, capture_output=True, timeout=5)
    if result.returncode != status:
        raise SystemExit(f"{command[0]} exited {result.returncode}, expected {status}")
    return result


def main():
    reference = ["node"]
    if run(["node", "--version"]).stdout.startswith(b"v20."):
        # The reference JSON reader uses the reviver's source text.
        reference.append("--harmony-json-parse-with-source")
    reference.append(HERE / "check.mjs")
    checkers = [reference]
    if native := os.environ.get("BLASTO_SPEC_TEST_CLI"):
        checkers.append([native, "spec", "check"])

    cart = json.loads((HERE / "cart.blastospec").read_bytes())
    cart["examples"].append({
        "id": "maximum", "rule": "Multiply the two maximum inputs.",
        "inputs": MAXIMUM, "expected": TOTAL,
    })
    header = {key: cart[key] for key in ("version", "operation", "revision", "inputs", "output")}
    cases = [{"id": row["id"], "inputs": row["inputs"]} for row in cart["examples"]]
    runner = [sys.executable, "-I", HERE / "measure.py"]

    scratch = HERE.parent / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job_032-") as work:
        fixture = Path(work) / "cart.blastospec"
        report = Path(work) / "report.json"
        fixture.write_text(json.dumps(cart), encoding="utf-8")
        for checker in checkers:
            plan = run([*checker, fixture, "--plan"]).stdout
            if json.loads(plan) != {**header, "cases": cases}:
                raise SystemExit("Expected the complete cart plan without answers")

        measured = run(runner, data=plan).stdout
        if json.loads(measured)["results"][-1] != {**cases[-1], "actual": TOTAL}:
            raise SystemExit("Unexpected maximum cart measurement")
        report.write_bytes(measured)
        for checker in checkers:
            reply = run([*checker, fixture, "--results", report, "--target", "python"])
            if json.loads(reply.stdout) != {"state": "examples-match", "target": "python", "examples": len(cases)}:
                raise SystemExit("Expected every cart measurement to match")

        # Change only the last row. Earlier measurements must stay unpublished.
        for field in MAXIMUM:
            inputs = {**MAXIMUM, field: 65536}
            invalid = json.loads(plan)
            invalid["cases"][-1]["inputs"] = inputs
            rejected = run(runner, status=1, data=json.dumps(invalid).encode())
            if rejected.stdout or rejected.stderr.strip() != b"Check the case inputs or state.":
                raise SystemExit(f"Expected input rejection and empty stdout for {field}=65536")

            cart["examples"][-1]["inputs"] = inputs
            bad = Path(work) / f"{field}.json"
            bad.write_text(json.dumps(cart), encoding="utf-8")
            for checker in checkers:
                reply = json.loads(run([*checker, bad, "--plan"], status=1).stdout)
                if reply != {"state": "invalid", "message": f"{field} needs a whole number from 0 to 65535."}:
                    raise SystemExit(f"Expected only a range error for {field}=65536")

    print(f"65535 × 65535 = {TOTAL} cents. Either input at 65536 rejected with no partial output.")
    print("Checked reference and native." if native else "Checked reference only. Native skipped.")


if __name__ == "__main__":
    main()
