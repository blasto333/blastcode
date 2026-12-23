"""Run with python3 -I spec/job_072.py. Set BLASTO_SPEC_TEST_CLI for native parity."""

import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
INTERFACE = {
    "version": 2,
    "operation": "sample.cube.faces.v1",
    "revision": 1,
    "inputs": {},
    "output": {"min": 0, "max": 12, "unit": "faces"},
}
EXAMPLE = {"id": "cube", "rule": "A cube has six faces.", "inputs": {}, "expected": 6}
SPEC = {**INTERFACE, "purpose": "Count the faces of a cube.", "examples": [EXAMPLE]}
PLAN = {**INTERFACE, "cases": [{"id": "cube", "inputs": {}}]}

# A saved synthetic observation, independent of the expected answer.
RESULT = {"id": "cube", "inputs": {}, "actual": 6}
REPORT = {**INTERFACE, "target": "sample", "results": [RESULT]}


def without_inputs(record):
    return {key: value for key, value in record.items() if key != "inputs"}


def exercise(commands, work):
    draft = work / "spec.json"
    saved = work / "report.json"

    def check(label, code, expected, *, spec=SPEC, plan=False, report=None):
        draft.write_text(json.dumps(spec), encoding="utf-8")
        args = [draft]
        if plan:
            args.append("--plan")
        if report is not None:
            saved.write_text(json.dumps(report), encoding="utf-8")
            args.extend(["--results", saved, "--target", "sample"])
        for name, command in commands.items():
            run = subprocess.run([*command, *args], capture_output=True, text=True, timeout=5)
            if run.returncode != code or run.stderr or json.loads(run.stdout) != expected:
                raise AssertionError(f"{name} {label} expected exit {code} and {expected}, got {run}")
        print(f"{', '.join(commands)} passed {label} (exit {code})")

    def invalid(label, message, **options):
        check(label, 1, {"state": "invalid", "message": message}, **options)

    check("validate", 0, {"state": "valid", "examples": 1})
    check("plan", 0, PLAN, plan=True)
    check("replay", 0, {"state": "examples-match", "target": "sample", "examples": 1}, report=REPORT)
    wrong = {**REPORT, "results": [{**RESULT, "actual": 5}]}
    mismatch = {"state": "mismatch", "target": "sample", "failed": ["cube"]}
    check("wrong answer", 4, mismatch, report=wrong)

    for answer in (6, 5):
        second = {**EXAMPLE, "id": "another", "expected": answer}
        duplicate = {**SPEC, "examples": [EXAMPLE, second]}
        invalid(f"repeat with {answer}", "Repeated or contradictory example inputs.", spec=duplicate, plan=True)

    invalid("missing spec.inputs", "Check fields in spec.", spec=without_inputs(SPEC), plan=True)
    missing = {**SPEC, "examples": [without_inputs(EXAMPLE)]}
    invalid("missing example.inputs", "Check fields in example.", spec=missing, plan=True)
    invalid("missing report.inputs", "Check fields in target report.", report=without_inputs(REPORT))
    missing = {**REPORT, "results": [without_inputs(RESULT)]}
    invalid("missing result.inputs", "Check fields in result.", report=missing)

    changed = "The reported names, limits, units or missing value policy differ from the spec."
    for value in (None, [], {"extra": 0}):
        invalid(f"report.inputs = {value}", changed, report={**REPORT, "inputs": value})
        bad = {**REPORT, "results": [{**RESULT, "inputs": value}]}
        invalid(f"result.inputs = {value}", "Check fields in example inputs.", report=bad)


def main():
    node = ["node"]
    # The reference JSON reader uses the original source of each number.
    if subprocess.check_output(["node", "--version"], text=True).startswith("v20."):
        node.append("--harmony-json-parse-with-source")
    commands = {"reference": [*node, ROOT / "spec/check.mjs"]}
    native = os.environ.get("BLASTO_SPEC_TEST_CLI")
    if native:
        commands["native"] = [native, "spec", "check"]
    else:
        print("Native comparison skipped (BLASTO_SPEC_TEST_CLI unset).")

    scratch = ROOT / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job_072-") as work:
        exercise(commands, Path(work))


if __name__ == "__main__":
    main()
