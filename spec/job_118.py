"""Run python3 -I spec/job_118.py to check a synthetic CSV import.

Set BLASTO_SPEC_TEST_CLI to a local build to compare both Spec checkers.
"""

import csv
import json
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
ROW = '"Clay, blue",'
COLUMNS = ("product", "note")
# Spec v2 uses integers. Give the two exact strings distinct IDs, including
# the empty string. Any other text (even a single space) has a third ID.
FIELD_IDS = {"": 0, "Clay, blue": 1}
INTERFACE = {
    "version": 2, "operation": "csv.import.field.v1", "revision": 1,
    "inputs": {
        "row": {"min": 1, "max": 1, "unit": "row-number"},
        "column": {"min": 1, "max": 2, "unit": "column-number"},
    },
    "output": {"min": 0, "max": 2, "unit": "field-id"},
}
DRAFT = {
    **INTERFACE,
    "purpose": "Read both fields of one synthetic CSV row.",
    "examples": [
        {"id": "product", "rule": "Keep Clay, blue together without the quotes.",
         "inputs": {"row": 1, "column": 1}, "expected": 1},
        {"id": "note", "rule": "Keep the trailing field as an empty string.",
         "inputs": {"row": 1, "column": 2}, "expected": 0},
    ],
}


def observations(fields):
    return [
        {"id": name, "inputs": {"row": 1, "column": column}, "actual": FIELD_IDS.get(value, 2)}
        for column, (name, value) in enumerate(zip(COLUMNS, fields, strict=True), 1)
    ]


def describe(reply):
    if reply["state"] != "mismatch":
        return reply["state"]
    # Spec sorts failed IDs alphabetically. Walk the original CSV columns instead.
    failed = [name for name in COLUMNS if name in reply["failed"]]
    first = failed[0]
    position = COLUMNS.index(first) + 1
    return f"failed {', '.join(failed)}. First failing column {position} ({first})"


def checkers():
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    yield [*node, ROOT / "spec/check.mjs"]
    if cli := os.environ.get("BLASTO_SPEC_TEST_CLI"):
        binary = Path(cli).resolve()
        if not binary.is_relative_to(ROOT):
            raise ValueError("Use a Blasto build in this copy.")
        yield [binary, "spec", "check"]


def replay(work):
    commands = list(checkers())
    draft = work / "csv.json"
    draft.write_text(json.dumps(DRAFT), encoding="utf-8")

    def check(label, results, failed=(), invalid=None):
        report = work / "report.json"
        data = {**INTERFACE, "target": "python-csv", "results": results}
        report.write_text(json.dumps(data), encoding="utf-8")
        if invalid:
            code, expected = 1, {"state": "invalid", "message": invalid}
        elif failed:
            code, expected = 4, {"state": "mismatch", "target": "python-csv", "failed": sorted(failed)}
        else:
            code, expected = 0, {"state": "examples-match", "target": "python-csv", "examples": 2}

        for command in commands:
            run = subprocess.run(
                [*command, draft, "--results", report, "--target", "python-csv"],
                capture_output=True, timeout=5,
            )
            reply = json.loads(run.stdout)
            if run.stderr or run.returncode != code or reply != expected:
                raise AssertionError(
                    f"Unexpected result for {label} — {describe(reply)} (exit {run.returncode})."
                )
        print(f"{label} — {describe(reply)} (exit {code})")

    fields, = csv.reader([ROW], strict=True)
    product, note = observations(fields)
    check("Quoted comma and empty note", [product, note])
    check("Comma lost", observations(["Clay blue", ""]), ("product",))
    check("Space in empty field", observations(["Clay, blue", " "]), ("note",))
    check("Both wrong, report reversed", observations(["Clay", " blue"])[::-1], ("product", "note"))

    incomplete = "Provide exactly one result per example."
    check("No product observation", [note], invalid=incomplete)
    check("No note observation", [product], invalid=incomplete)
    check("Duplicate product", [product, product], invalid="Unknown or repeated result ID.")
    check("Stale note column", [product, {**note, "inputs": product["inputs"]}],
          invalid="Different inputs for example note. Report used column=1, spec requires column=2.")
    check("Wrong product and null note", [{**product, "actual": 2}, {**note, "actual": None}],
          invalid="note needs a whole number from 0 to 2.")
    print("Reference and native agreed." if len(commands) == 2 else "Reference only. Native checker not configured.")


if __name__ == "__main__":
    scratch = ROOT / ".scratch"
    scratch.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="job-118-") as directory:
        replay(Path(directory))
