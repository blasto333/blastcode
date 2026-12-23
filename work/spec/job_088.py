"""Run with python3 -I spec/job_088.py. Set BLASTO_SPEC_TEST_CLI to also check a local build."""

import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
FLOW = "spec/class-flow.blastospec"


def run(command, status=0, data=None):
    result = subprocess.run(command, cwd=ROOT, input=data, capture_output=True, timeout=10)
    if result.returncode != status or result.stderr:
        raise AssertionError(f"{command} expected exit {status}, got {result}")
    return result.stdout


def encode(value):
    return json.dumps(value, separators=(",", ":")).encode()


def replay(work):
    node = ["node"]
    if run([*node, "--version"]).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    reference = [*node, "spec/check.mjs"]
    checkers = {"reference": reference}
    native = os.environ.get("BLASTO_SPEC_TEST_CLI")
    if native:
        checkers["native"] = [native, "spec", "check"]

    plan = work / "plan.json"
    source = work / "python.json"
    candidate = work / "javascript.json"
    plan.write_bytes(run([*reference, FLOW, "--plan"]))
    source.write_bytes(run([sys.executable, "-I", "spec/measure.py"], data=plan.read_bytes()))
    clean = run([*node, "spec/workflow-runner.mjs", plan])
    targets = {"sourceTarget": "python", "candidateTarget": "javascript"}

    def compare(stage, raw, status, expected):
        candidate.write_bytes(raw)
        for name, command in checkers.items():
            args = [*command, FLOW, "--compare", "python", source, "javascript", candidate]
            reply = json.loads(run(args, status))
            if reply != expected:
                raise AssertionError(f"{name} {stage}: expected {expected}, got {reply}")
            print(f"{name} {stage}: {reply['state']} (exit {status})")

    compare("clean", clean, 0, {**targets, "state": "examples-match", "examples": 2})

    # Ignore the morning undo, leaving the subsequent reset and restart intact.
    report = json.loads(clean)
    report["results"][0]["steps"][2].update(state={"guests": 2}, actual=3)
    saved = encode(report)
    correct = {"state": {"guests": 1}, "output": 4}
    mismatch = {**targets, "state": "mismatch", "mismatches": [{
        "id": "morning", "step": 3, "action": "undo", "inputs": {},
        "expected": correct, "source": correct, "candidate": {"state": {"guests": 2}, "output": 3},
    }]}
    compare("broken undo", saved, 4, mismatch)

    # The last check-in repeats an earlier step. Splice only its last occurrence
    # so the raw JSON reaches the checker with both spellings intact.
    restart = report["results"][-1]
    prefix, step, suffix = saved.rpartition(encode(restart["steps"][-1]))
    plain, escaped = b'"actual":4', br'"act\u0075al":4'
    if restart["id"] != "restart" or step.count(plain) != 1:
        raise AssertionError("Expected four seats after the last restart step")

    def with_members(*members):
        return prefix + step.replace(plain, b",".join(members)) + suffix

    compare("escaped key alone", with_members(escaped), 4, mismatch)
    compare("duplicate key", with_members(plain, escaped), 1, {
        "state": "invalid",
        "message": "Use a regular UTF-8 JSON file up to 64 KiB with unique keys and unsigned integers.",
    })
    compare("restored", saved, 4, mismatch)
    if not native:
        print("Native checker skipped (BLASTO_SPEC_TEST_CLI unset).")


if __name__ == "__main__":
    scratch = ROOT / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="job_088-", dir=scratch) as directory:
        replay(Path(directory))
