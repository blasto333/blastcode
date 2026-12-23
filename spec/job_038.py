"""Run python3 -I spec/job_038.py to replay two synthetic free-sample mistakes.

Add --native to check the same reports with .scratch/target/debug/blasto too.
"""

import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
SPEC = ROOT / "spec"
CART = SPEC / "cart-flow.blastospec"
SCRATCH = ROOT / ".scratch"


def save(work, name, report):
    path = work / name
    path.write_text(json.dumps(report), encoding="utf-8")
    return path


def samples(report):
    return next(row for row in report["results"] if row["id"] == "samples")


def snapshot(quantity):
    return {"state": {"price": 0, "quantity": quantity}, "output": 0}


def compare(checkers, source, candidate, status, expected):
    args = [CART, "--compare", "python", source, "javascript", candidate]
    for checker in checkers:
        result = subprocess.run([*checker, *args], capture_output=True, text=True)
        if result.returncode != status or result.stderr:
            raise RuntimeError(f"{checker} exited {result.returncode}\n{result.stderr}{result.stdout}")
        reply = json.loads(result.stdout)
        # Python otherwise treats false as equal to zero.
        if json.dumps(reply, sort_keys=True) != json.dumps(expected, sort_keys=True):
            raise AssertionError(f"{checker} returned {reply!r}, expected {expected!r}")
    return reply


def replay(work, native):
    node = ["node"]
    # On Node 20 the reference JSON reader needs the parser's source text flag.
    if subprocess.check_output([*node, "--version"]).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    reference = [*node, SPEC / "check.mjs"]
    checkers = [reference]
    if native:
        cli = SCRATCH / "target/debug/blasto"
        if not cli.is_file():
            sys.exit("The native check requires .scratch/target/debug/blasto.")
        checkers.append([cli, "spec", "check"])

    plan = subprocess.check_output([*reference, CART, "--plan"])
    plan_file = work / "plan.json"
    plan_file.write_bytes(plan)
    python = [sys.executable, "-I", SPEC / "measure.py"]
    javascript = [*node, SPEC / "workflow-runner.mjs", plan_file]
    source = json.loads(subprocess.check_output(python, input=plan))
    candidate = json.loads(subprocess.check_output(javascript))
    targets = {"sourceTarget": "python", "candidateTarget": "javascript"}
    compare(checkers, save(work, "python.json", source), save(work, "javascript.json", candidate),
            0, {"state": "examples-match", **targets, "examples": 2})

    # Change only the recorded quantity after add(2). Both carts still remove
    # three samples and end empty, and every sample total stays at zero.
    for report, quantity in [(source, 1), (candidate, 2)]:
        row = samples(report)
        add, remove = row["steps"]
        totals = [row["actual"], add["actual"], remove["actual"]]
        if totals != [0, 0, 0] or remove["state"] != {"price": 0, "quantity": 0}:
            raise AssertionError(row)
        add["state"]["quantity"] = quantity

    before = save(work, "source.json", source)
    after = save(work, "candidate.json", candidate)
    difference = {
        "id": "samples", "step": 1, "action": "add", "inputs": {"count": 2},
        "expected": snapshot(3), "source": snapshot(1), "candidate": snapshot(2),
    }
    reply = compare(checkers, before, after, 4,
                    {"state": "mismatch", **targets, "mismatches": [difference]})

    # A stale final call invalidates the whole comparison, even after a mismatch.
    samples(candidate)["steps"][1]["inputs"]["count"] = 2
    compare(checkers, before, save(work, "stale.json", candidate), 1, {
        "state": "invalid", "message": "Different action or inputs for samples step 2.",
    })
    return reply


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--native"]):
        sys.exit("Usage: python3 -I spec/job_038.py [--native]")
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job_038-") as folder:
        print(json.dumps(replay(Path(folder), "--native" in sys.argv), indent=2))
