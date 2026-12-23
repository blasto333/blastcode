"""Run python3 -I spec/job_146.py, optionally with BLASTO_SPEC_TEST_CLI set.

Each synthetic run has a positive decimal count followed by one ASCII letter,
even for singletons. The empty string has no runs. Each example fits 16 characters
at every step so Spec v4 can compare the complete text as numeric state.
"""

import json
import os
import re
import subprocess
import sys
from itertools import groupby
from pathlib import Path
from tempfile import TemporaryDirectory


HERE = Path(__file__).resolve().parent
LIMIT = 16
RUN = re.compile(r"([1-9][0-9]?)([A-Za-z])")
EXAMPLES = [
    ("empty", "", ""),
    ("single", "X", "1X"),
    ("alternating", "aBaB", "1a1B1a1B"),
    ("long", "A" * 12 + "B", "12A1B"),
    ("mixed", "AAABBACCCC", "3A2B1A4C"),
]


def encode(text):
    if len(text) > LIMIT or not re.fullmatch("[A-Za-z]*", text):
        raise ValueError("Expected up to 16 ASCII letters.")
    return "".join(f"{len(list(run))}{letter}" for letter, run in groupby(text))


def decode(encoded):
    text = ""
    pos = 0
    while pos < len(encoded):
        run = RUN.match(encoded, pos)
        if not run or len(text) + int(run[1]) > LIMIT:
            raise ValueError("Invalid run-length encoding.")
        text += run[2] * int(run[1])
        pos = run.end()
    return text


def run_decoder(encoded, reject=False):
    command = [sys.executable, "-I", __file__, "--decode", encoded]
    result = subprocess.run(command, capture_output=True, timeout=5)
    if reject:
        if (result.returncode, result.stdout, result.stderr) != (1, b"", b"Invalid run-length encoding.\n"):
            raise SystemExit("Corrupt input must fail with no decoded output.")
    else:
        if result.returncode or result.stderr:
            raise SystemExit("Valid encoding rejected.")
        return result.stdout.decode("ascii")


def state(text):
    if len(text) > LIMIT:
        raise ValueError("Example exceeds the Spec state width.")
    return {f"c{i}": ord(char) for i, char in enumerate(text.ljust(LIMIT, "\0"))}


def trace(name, original, encoded, decoded, field):
    return {
        "id": name, "initial": state(original), field: len(original),
        "steps": [
            {"action": "encode", "inputs": {}, "state": state(encoded), field: len(encoded)},
            {"action": "decode", "inputs": {}, "state": state(decoded), field: len(decoded)},
        ],
    }


def exercise(work):
    def save(name, data):
        path = work / name
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    interface = {
        "version": 4, "operation": "rle.roundtrip.v1", "revision": 1,
        "state": {key: {"min": 0, "max": 127, "unit": "ascii"} for key in state("")},
        "actions": {"encode": {}, "decode": {}},
        "output": {"min": 0, "max": LIMIT, "unit": "characters"},
    }
    examples = [
        {**trace(name, plain, wire, plain, "expected"), "rule": "Encode runs and recover the input."}
        for name, plain, wire in EXAMPLES
    ]
    draft = save("rle.json", {**interface, "purpose": "Round-trip ASCII letters.", "examples": examples})
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = [[*node, HERE / "check.mjs"]]
    if cli := os.environ.get("BLASTO_SPEC_TEST_CLI"):
        native = Path(cli).resolve()
        if not native.is_relative_to(HERE.parent):
            raise SystemExit("Use a native build in this checkout.")
        commands.append([native, "spec", "check"])

    def check(code, *args):
        replies = []
        for command in commands:
            result = subprocess.run([*command, draft, *args], capture_output=True, timeout=5)
            if result.returncode != code or result.stderr:
                raise SystemExit(f"Expected checker exit {code}, got {result.returncode}.")
            replies.append(json.loads(result.stdout))
        if replies[0] != replies[-1]:
            raise SystemExit("Native and reference checkers disagree.")
        return replies[0]

    plan = check(0, "--plan")
    calls = [{"action": action, "inputs": {}} for action in ("encode", "decode")]
    cases = [{"id": name, "initial": state(plain), "steps": calls} for name, plain, _ in EXAMPLES]
    if plan != {**interface, "cases": cases}:
        raise SystemExit("Expected only starting text and ordered calls in the plan.")

    results = []
    for case in plan["cases"]:
        plain = "".join(chr(case["initial"][f"c{i}"]) for i in range(LIMIT)).rstrip("\0")
        wire = encode(plain)
        restored = run_decoder(wire)
        results.append(trace(case["id"], plain, wire, restored, "actual"))
        if case["id"] == "mixed":
            # Truncation, a zero count, trailing junk and a cumulative overflow.
            for bad in (wire[:-1], wire[:-2] + "0C", wire + "!", wire + "7D"):
                run_decoder(bad, reject=True)

    report = {**interface, "target": "python", "results": results}

    def replay(code, name):
        return check(code, "--results", save(name, report), "--target", "python")

    if replay(0, "valid.json") != {"state": "examples-match", "target": "python", "examples": len(examples)}:
        raise SystemExit("Expected every round trip to match.")

    # Change one letter at a time, leaving both lengths and the other step intact.
    steps = next(row["steps"] for row in results if row["id"] == "mixed")
    for index, changed in enumerate(("3A2B1A4D", "AAABBACCCD")):
        original = steps[index]["state"]
        steps[index]["state"] = state(changed)
        wrong = replay(4, f"wrong-{index}.json")
        if [(m["id"], m["step"]) for m in wrong["mismatches"]] != [("mixed", index + 1)]:
            raise SystemExit("Expected only the changed step to fail.")
        steps[index]["state"] = original

    # A missing decode invalidates the report even if an earlier error is visible.
    steps[0]["state"] = state("3A2B1A4D")
    steps.pop()
    partial = replay(1, "incomplete.json")
    if partial["state"] != "invalid" or "mismatches" in partial:
        raise SystemExit("An incomplete round trip must invalidate the whole report.")
    print(f"{len(results)} round trips matched. Four invalid encodings failed with empty stdout.")
    print("Wrong letters detected at their respective steps. Missing decode step rejected.")
    print("Native and reference agreed." if cli else "Reference only. Native skipped.")


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--decode":
        try:
            sys.stdout.write(decode(sys.argv[2]))
        except ValueError as error:
            sys.exit(str(error))
    elif len(sys.argv) == 1:
        scratch = HERE.parent / ".scratch"
        scratch.mkdir(exist_ok=True)
        with TemporaryDirectory(dir=scratch, prefix="job-146-") as folder:
            exercise(Path(folder))
    else:
        sys.exit("Usage: python3 -I spec/job_146.py [--decode ENCODED]")
