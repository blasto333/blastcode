"""Run python3 -I spec/job_170.py [--native] for a synthetic account display.

The four-character suffix is a fixture choice. The native option also checks
the same reports with a local build at .scratch/target/debug/blasto.
"""

import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"
LABELS = {"short": "QZ", "boundary": "WKXV", "long": "ABCDEFGH"}
SAVED = {"short": "**", "boundary": "****", "long": "****EFGH"}
INTERFACE = {
    "version": 2, "operation": "example.account.mask.v1", "revision": 1,
    "inputs": {"length": {"min": 1, "max": 8, "unit": "characters"}},
    "output": {"min": 0, "max": 8, "unit": "visible_characters"},
}


def mask(label):
    if not isinstance(label, str) or not label:
        raise ValueError("Expected a nonempty account label.")
    if len(label) <= 4:
        return "*" * len(label)
    return "*" * (len(label) - 4) + label[-4:]


def measure(displays):
    # Validate the actual text before reducing it to numbers for Spec. Neither
    # labels nor displayed characters belong in a report or diagnostic.
    if not isinstance(displays, dict) or displays.keys() != LABELS.keys():
        raise ValueError("Expected one display per example.")
    rows = []
    for name, display in displays.items():
        label = LABELS[name]
        if not isinstance(display, str) or len(display) != len(label):
            raise ValueError("Invalid display length.")
        suffix = display.lstrip("*")
        if not label.endswith(suffix):
            raise ValueError("Invalid display suffix.")
        rows.append({"id": name, "inputs": {"length": len(label)}, "actual": len(suffix)})
    return rows


def replay(folder, checkers):
    draft = folder / "example.json"
    examples = [
        {"id": "short", "inputs": {"length": 2}, "expected": 0,
         "rule": "Hide every character of a short label."},
        {"id": "boundary", "inputs": {"length": 4}, "expected": 0,
         "rule": "Hide the whole label when it fits in the suffix."},
        {"id": "long", "inputs": {"length": 8}, "expected": 4,
         "rule": "Show only the last four characters of this long example."},
    ]
    draft.write_text(json.dumps({**INTERFACE, "purpose": "Check mixed account displays.",
                                 "examples": examples}), encoding="utf-8")

    def check(rows, code, expected):
        report = folder / "report.json"
        report.write_text(json.dumps({**INTERFACE, "target": "python", "results": rows}),
                          encoding="utf-8")
        for name, command in checkers.items():
            result = subprocess.run(
                [*command, draft, "--results", report, "--target", "python"],
                capture_output=True, timeout=5,
            )
            if result.returncode != code or result.stderr or json.loads(result.stdout) != expected:
                raise SystemExit(f"Unexpected {name} result for {expected['state']}.")

    displays = {name: mask(label) for name, label in LABELS.items()}
    if displays != SAVED:
        raise SystemExit("The mixed display differs from the saved example.")
    rows = measure(displays)
    check(rows, 0, {"state": "examples-match", "target": "python", "examples": 3})

    # Keep the other displays correct, even when the faulty row comes last.
    for name, wrong in [
        ("short", "*" + LABELS["short"][-1]),
        ("short", LABELS["short"]),
        ("boundary", LABELS["boundary"]),
        ("long", "********"),
    ]:
        changed = {key: value for key, value in SAVED.items() if key != name}
        changed[name] = wrong
        check(measure(changed), 4, {"state": "mismatch", "target": "python", "failed": [name]})

    check(rows[1:], 1, {"state": "invalid", "message": "Provide exactly one result per example."})
    check([{**rows[0], "actual": False}, *rows[1:]], 1,
          {"state": "invalid", "message": "short needs a whole number from 0 to 8."})
    print("Checked " + " and ".join(checkers) + ". Short and boundary labels fully masked.")
    print("Long suffix matched. Four faulty displays failed and two invalid reports were rejected.")


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--native"]):
        sys.exit("Usage: python3 -I spec/job_170.py [--native]")
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = {"reference": [*node, SPEC / "check.mjs"]}
    if "--native" in sys.argv:
        cli = SCRATCH / "target/debug/blasto"
        if not cli.is_file():
            sys.exit("Build .scratch/target/debug/blasto first.")
        commands["native"] = [cli, "spec", "check"]
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job-170-") as directory:
        replay(Path(directory), commands)
