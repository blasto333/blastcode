"""Replay synthetic title-case results with python3 -I spec/job_178.py.

Add --native to also check .scratch/target/debug/blasto from this copy.
"""

import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"

# Literal examples only. No general casing or word-boundary policy is implied.
EXAMPLES = [
    ("french", "  déjà  vu  ", "  Déjà  Vu  "),
    ("greek", "έλα   εδώ", "Έλα   Εδώ"),
]
SAVED = {"  déjà  vu  ": "  Déjà  Vu  ", "έλα   εδώ": "Έλα   Εδώ"}


def code_point(text, index):
    return ord(text[index]) if index < len(text) else {"missing": True}


def title_spec():
    # Version 3 can check one code point per lookup. Check one past the
    # expected text too, so even an extra trailing space fails.
    rows = []
    for sample, (name, source, expected) in enumerate(EXAMPLES):
        for index in range(len(expected) + 1):
            rows.append({
                "id": f"{name}-{index:02d}",
                "rule": f"Read position {index} of the title-case result for {source!r}.",
                "inputs": {"sample": sample, "index": index},
                "expected": code_point(expected, index),
            })
    return {
        "version": 3, "operation": "title.case.v1", "revision": 1,
        "purpose": "Check exact title-case text, including every space.",
        "inputs": {
            "sample": {"min": 0, "max": len(EXAMPLES) - 1, "unit": "sample-id"},
            "index": {"min": 0, "max": max(len(row[2]) for row in EXAMPLES), "unit": "index"},
        },
        "output": {"min": 0, "max": 0x10FFFF, "unit": "code-point", "allowMissing": True},
        "examples": rows,
    }


def measure(plan, replies):
    interface = plan.copy()
    rows = []
    for case in interface.pop("cases"):
        inputs = case["inputs"]
        source = EXAMPLES[inputs["sample"]][1]
        rows.append({**case, "actual": code_point(replies[source], inputs["index"])})
    return {**interface, "target": "saved", "results": rows}


def replay(work, native):
    node = ["node"]
    # Node 20 needs this flag for the reference checker's JSON number validation.
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = [[*node, SPEC / "check.mjs"]]
    if native:
        cli = SCRATCH / "target/debug/blasto"
        if not cli.is_file():
            sys.exit("The native check requires .scratch/target/debug/blasto.")
        checkers.append([cli, "spec", "check"])

    draft = work / "title.json"
    draft.write_text(json.dumps(title_spec(), ensure_ascii=False), encoding="utf-8")

    def check(status, *args):
        replies = []
        for command in checkers:
            run = subprocess.run([*command, draft, *args], capture_output=True, timeout=5)
            if run.returncode != status or run.stderr:
                raise SystemExit(f"{command[0]} returned {run.returncode}, expected {status}.")
            replies.append(json.loads(run.stdout))
        if replies[0] != replies[-1]:
            raise SystemExit("Native and reference results differ.")
        return replies[0]

    plan = check(0, "--plan")

    def verify(label, report, status, expected):
        path = work / f"{label}.json"
        path.write_text(json.dumps(report), encoding="utf-8")
        result = check(status, "--results", path, "--target", "saved")
        if result != expected:
            raise SystemExit(f"Unexpected {label} result: {result}")
        print(label, result["state"], f"(exit {status})", *result.get("failed", []))

    verify("exact", measure(plan, SAVED), 0, {
        "state": "examples-match", "target": "saved", "examples": len(plan["cases"]),
    })
    # IDs use zero-based positions. A nonbreaking space changes just one
    # position, while a dropped space also shifts the following letters.
    for label, source, text, failed in [
        ("changed-space", "  déjà  vu  ", "  Déjà \u00a0Vu  ", ["french-07"]),
        ("dropped-space", "  déjà  vu  ", "  Déjà Vu  ", ["french-07", "french-08", "french-09", "french-11"]),
        ("extra-space", "  déjà  vu  ", "  Déjà  Vu   ", ["french-12"]),
        ("wrong-case", "έλα   εδώ", "έλα   Εδώ", ["greek-00"]),
    ]:
        report = measure(plan, {**SAVED, source: text})
        verify(label, report, 4, {"state": "mismatch", "target": "saved", "failed": failed})

    # A missing character has an explicit result. A missing row is invalid.
    incomplete = measure(plan, SAVED)
    incomplete["results"].pop()
    verify("incomplete", incomplete, 1, {
        "state": "invalid", "message": "Provide exactly one result per example.",
    })
    print("Native and reference agreed." if native else "Reference only.")


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--native"]):
        sys.exit("Usage: python3 -I spec/job_178.py [--native]")
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job-178-") as directory:
        replay(Path(directory), "--native" in sys.argv)
