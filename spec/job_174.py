"""Run python3 -I spec/job_174.py [--native] for the synthetic examples.

Pass exact-fit or long-word to check a saved JSON array of lines on stdin.
For example, echo '["red mug", "for Sam"]' | python3 -I spec/job_174.py exact-fit
In this mode exit 0 means match, 4 names the first differing line and 1 means invalid.
Keeping an overlong word intact is a choice for these examples only.
"""

import argparse
from copy import deepcopy
from itertools import zip_longest
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import textwrap


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"
CASES = {
    "exact-fit": (7, "red mug for Sam", ["red mug", "for Sam"]),
    "long-word": (6, "a clay sculpture on sale", ["a clay", "sculpture", "on", "sale"]),
}


def documents(name, lines):
    width, text, expected = CASES[name]
    # Spec v3 has numeric outputs. Give each distinct literal its own number.
    # Zero means other text, including a blank line. Absence is separate.
    codes = {line: i for i, line in enumerate(expected, 1)}

    def encode(rows, index):
        if index >= len(rows):
            return {"missing": True}
        return codes.get(rows[index], 0)

    # Always check one position past the last expected line to catch extra output.
    count = len(expected) + 1
    header = {
        "version": 3, "operation": f"wrap.{name}.v1", "revision": 1,
        "inputs": {"width": {"min": 1, "max": width, "unit": "characters"},
                   "line": {"min": 1, "max": count, "unit": "line-number"}},
        "output": {"min": 0, "max": len(expected), "unit": "line-id", "allowMissing": True},
    }
    examples, results = [], []
    for i in range(count):
        row = {"id": f"{name}-line-{i + 1}", "inputs": {"width": width, "line": i + 1}}
        examples.append({**row, "rule": f"Check line {i + 1}.", "expected": encode(expected, i)})
        results.append({**row, "actual": encode(lines, i)})
    draft = {**header, "purpose": f"Wrap '{text}' at width {width}.", "examples": examples}
    report = {**header, "target": "saved", "results": results}
    return draft, deepcopy(report)  # Keep report edits independent of the draft.


def replay(checkers, draft, report):
    with TemporaryDirectory(dir=SCRATCH, prefix="wrap-") as directory:
        spec = Path(directory) / "spec.json"
        saved = Path(directory) / "report.json"
        spec.write_text(json.dumps(draft), encoding="utf-8")
        saved.write_text(json.dumps(report), encoding="utf-8")
        reference = None
        for checker in checkers:
            run = subprocess.run([*checker, spec, "--results", saved, "--target", "saved"],
                                 capture_output=True, timeout=5)
            if run.stderr or run.returncode not in (0, 1, 4):
                raise SystemExit(f"Checker failed with exit {run.returncode}.")
            result = run.returncode, json.loads(run.stdout)
            if reference is not None and result != reference:
                raise SystemExit("Native and reference checkers disagree.")
            reference = result
        return reference


def check(checkers, name, lines):
    if not isinstance(lines, list) or any(
        not isinstance(line, str) or (line and line.splitlines() != [line]) for line in lines
    ):
        return 1, {"state": "invalid", "message": "Use a JSON array of single lines."}
    draft, report = documents(name, lines)
    code, reply = replay(checkers, draft, report)
    # Check the failed IDs against literal text in line order, including gaps.
    expected = CASES[name][2]
    pairs = zip_longest(expected, lines[:len(expected) + 1])
    failures = [i for i, (want, got) in enumerate(pairs, 1) if want != got]
    if failures:
        ids = sorted(f"{name}-line-{i}" for i in failures)
        if code != 4 or reply != {"state": "mismatch", "target": "saved", "failed": ids}:
            raise SystemExit(f"Expected a mismatch starting at {name} line {failures[0]}.")
        first = failures[0]
        reason = "different text"
        if first > len(expected):
            reason = "extra line"
        elif first > len(lines):
            reason = "missing line"
        return 4, {"state": "mismatch", "case": name, "line": first,
                   "message": f"First difference on line {first} ({reason})."}
    if code != 0 or reply != {"state": "examples-match", "target": "saved", "examples": len(expected) + 1}:
        raise SystemExit(f"Expected all lines to match for {name}.")
    return 0, {"state": "examples-match", "case": name, "lines": len(expected)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("case", nargs="?", choices=CASES)
    parser.add_argument("--native", action="store_true", help="also check .scratch/target/debug/blasto")
    args = parser.parse_args()
    SCRATCH.mkdir(exist_ok=True)
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = [[*node, SPEC / "check.mjs"]]
    if args.native:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            sys.exit("Missing .scratch/target/debug/blasto.")
        checkers.append([binary, "spec", "check"])

    if args.case:
        try:
            lines = json.loads(sys.stdin.buffer.read().decode("utf-8"))
        except (ValueError, RecursionError):
            lines = None
        code, reply = check(checkers, args.case, lines)
        print(json.dumps(reply))
        return code

    for name, (width, text, _) in CASES.items():
        lines = textwrap.wrap(text, width, break_long_words=False)
        code, reply = check(checkers, name, lines)
        print(json.dumps(reply))
        if code:
            return code

    for name, lines, first in [
        ("exact-fit", ["red", "mug", "for Sam"], 1),
        ("long-word", ["a clay", "sculpt", "ure on", "sale"], 2),
        ("long-word", ["a clay", "sculpture", "on sale"], 3),
        ("long-word", ["a clay", "sculpture", "on"], 4),
        ("exact-fit", ["red mug", "for Sam", ""], 3),
    ]:
        code, reply = check(checkers, name, lines)
        if code != 4 or reply.get("line") != first:
            raise SystemExit(f"Expected {name} to fail first on line {first}.")
        print(json.dumps(reply))

    # A stale final input invalidates the report even after an earlier mistake.
    draft, report = documents("exact-fit", ["red", "mug", "for Sam"])
    report["results"][-1]["inputs"]["width"] = 6
    code, reply = replay(checkers, draft, report)
    if (code != 1 or set(reply) != {"state", "message"} or reply["state"] != "invalid"
            or "width" not in reply["message"]):
        raise SystemExit("Expected an invalid report for the stale width.")
    print(json.dumps(reply))
    return 0


if __name__ == "__main__":
    sys.exit(main())
