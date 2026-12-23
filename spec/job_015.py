"""Run python3 -I spec/job_015.py to check a paid cart after clear.

Add --native to also compare .scratch/target/release/blasto with the reference.
"""

import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"
BLASTO = SCRATCH / "target/release/blasto"
REFILL = {
    "id": "refill",
    "rule": "Clear the line, then charge only for the new items at the original price.",
    "initial": {"price": 375, "quantity": 2},
    "expected": 750,
    "steps": [
        {"action": "clear", "inputs": {}, "state": {"price": 375, "quantity": 0}, "expected": 0},
        {"action": "add", "inputs": {"count": 3}, "state": {"price": 375, "quantity": 3}, "expected": 1125},
    ],
}


def expect(actual, expected):
    if actual != expected:
        raise AssertionError(f"Expected {expected!r}, got {actual!r}")


def invoke(command, code):
    result = subprocess.run(command, capture_output=True, timeout=5)
    if result.returncode != code or result.stderr:
        raise AssertionError(f"Expected exit {code}, got {result.returncode}. "
                             f"{result.stdout!r} {result.stderr!r}")
    reply = json.loads(result.stdout)
    if code == 1:
        # Invalid reports can have different diagnostic wording.
        reply.pop("message", None)
        expect(reply, {"state": "invalid"})
    if code == 4:
        expect(reply["state"], "mismatch")
    return reply


def replay(work, native):
    node = ["node"]
    if subprocess.check_output(["node", "--version"]).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")

    def save(name, data):
        path = work / name
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    baseline = SPEC / "cart-flow.blastospec"
    draft = json.loads(baseline.read_bytes())
    draft["examples"].append(REFILL)
    flow = save("flow.json", draft)

    def check(code, *args):
        reference = invoke([*node, SPEC / "check.mjs", flow, *args], code)
        if native:
            expect(invoke([BLASTO, "spec", "check", flow, *args], code), reference)
        return reference

    expect(check(3, "--against", baseline), {
        "state": "review-needed", "changes": ["Added scenario refill with 2 steps."],
    })
    plan = save("plan.json", check(0, "--plan"))
    python = work / "python.json"
    javascript = work / "javascript.json"
    python.write_bytes(subprocess.check_output(
        [sys.executable, "-I", SPEC / "measure.py"], input=plan.read_bytes(), timeout=5))
    javascript.write_bytes(subprocess.check_output(
        [*node, SPEC / "workflow-runner.mjs", plan], timeout=5))
    pair = ["--compare", "python", python, "javascript"]
    expect(check(0, *pair, javascript), {
        "state": "examples-match", "examples": len(draft["examples"]),
        "sourceTarget": "python", "candidateTarget": "javascript",
    })

    # Lose only the price at clear. The zero total and subsequent add stay correct.
    report = json.loads(javascript.read_bytes())
    clear, add = next(row["steps"] for row in report["results"] if row["id"] == "refill")
    clear["state"]["price"] = 0
    lost = save("lost.json", report)
    correct = {"state": {"price": 375, "quantity": 0}, "output": 0}
    broken = {"state": {"price": 0, "quantity": 0}, "output": 0}
    mismatch = {"id": "refill", "step": 1, "action": "clear", "inputs": {}, "expected": correct}
    expect(check(4, *pair, lost)["mismatches"], [{**mismatch, "source": correct, "candidate": broken}])
    expect(check(4, "--results", lost, "--target", "javascript")["mismatches"],
           [{**mismatch, "actual": broken}])

    # A missing field or a stale add invalidates the entire history.
    del clear["state"]["price"]
    check(1, *pair, save("missing.json", report))
    clear["state"]["price"] = 0
    add["inputs"]["count"] = 2
    check(1, *pair, save("stale.json", report))
    print("Python and JavaScript kept 375 cents per item. Totals went from 750 to 0 to 1125 cents.")
    print("Simulated price loss flagged only at step 1 (clear). Missing price and stale add rejected.")
    if native:
        print("Native and reference checkers agreed.")


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--native"]):
        sys.exit("Usage: python3 -I spec/job_015.py [--native]")
    native = "--native" in sys.argv[1:]
    if native and not BLASTO.is_file():
        sys.exit("Native comparison requires a local .scratch/target/release/blasto build.")
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="refill-", dir=SCRATCH) as directory:
        replay(Path(directory), native)
