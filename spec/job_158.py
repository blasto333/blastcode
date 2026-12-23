"""Run python3 -I spec/job_158.py to replay synthetic base conversions offline.

Add --native to compare the reference with .scratch/target/debug/blasto.
"""

import argparse
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"

# Value, base, minimum digits (excluding the prefix), expected text.
CASES = {
    "binary": (5, 2, 0, "0b101"),
    "binary-padded": (5, 2, 5, "0b00101"),
    "octal": (8, 8, 0, "0o10"),
    "octal-padded": (8, 8, 4, "0o0010"),
    "hex": (10, 16, 0, "0xa"),
    "hex-padded": (10, 16, 4, "0x000a"),
    "zero": (0, 16, 0, "0x0"),
    "zero-padded": (0, 16, 4, "0x0000"),
}


def compare(replies):
    """Compare the saved strings verbatim, before classifying any differences."""
    if not isinstance(replies, dict) or replies.keys() != CASES.keys():
        raise ValueError("Supply one reply for each conversion.")
    failures = {}
    for name, (_, _, _, expected) in CASES.items():
        actual = replies[name]
        if not isinstance(actual, str):
            raise ValueError("Conversion results must be strings.")
        if actual == expected:
            continue
        if actual[:2] != expected[:2]:
            failures[name] = "wrong base prefix"
        else:
            short, long = sorted((expected[2:], actual[2:]), key=len)
            if short and long == "0" * (len(long) - len(short)) + short:
                failures[name] = "wrong number of leading zeros"
            else:
                failures[name] = "wrong digits"
    return failures


def observation(text, position):
    if position == 0:
        return len(text)
    return ord(text[position - 1]) if position <= len(text) else 0


def fixtures(replies):
    # Spec v2 has integer outputs. Position zero measures length, then each
    # position measures one character. Length also catches extra trailing text.
    interface = {
        "version": 2, "operation": "base.format.v1", "revision": 1,
        "inputs": {
            "value": {"min": 0, "max": 255, "unit": "integer"},
            "base": {"min": 2, "max": 16, "unit": "radix"},
            "width": {"min": 0, "max": 8, "unit": "digits"},
            "position": {"min": 0, "max": 10, "unit": "characters"},
        },
        "output": {"min": 0, "max": 0x10FFFF, "unit": "number"},
    }
    examples, results = [], []
    for name, (value, base, width, expected) in CASES.items():
        actual = replies[name]
        for pos in range(len(expected) + 1):
            inputs = dict(value=value, base=base, width=width, position=pos)
            case = {"id": f"{name}-{pos}", "inputs": inputs}
            rule = ("Return the character code at this position or zero past the end." if pos
                    else "Count every character, including the prefix and leading zeros.")
            examples.append(dict(case, rule=rule, expected=observation(expected, pos)))
            results.append(dict(case, actual=observation(actual, pos)))
    draft = dict(interface, purpose="Check formatted base conversions.", examples=examples)
    report = dict(interface, target="synthetic", results=results)
    return draft, report


def replay(commands, folder, replies, expected_failures):
    failures = compare(replies)
    if failures != {name: reason for name, (reason, _) in expected_failures.items()}:
        raise AssertionError(f"Unexpected conversion failures {failures}")
    draft, report = fixtures(replies)
    spec, saved = folder / "spec.json", folder / "report.json"
    spec.write_text(json.dumps(draft), encoding="utf-8")

    def check(code, expected):
        saved.write_text(json.dumps(report), encoding="utf-8")
        for command in commands:
            run = subprocess.run([*command, spec, "--results", saved, "--target", "synthetic"],
                                 capture_output=True, timeout=5)
            if run.returncode != code or run.stderr or json.loads(run.stdout) != expected:
                raise AssertionError((command, run.returncode, run.stdout, run.stderr))

    if failures:
        failed = sorted(f"{name}-{pos}" for name, (_, positions) in expected_failures.items()
                        for pos in positions)
        check(4, dict(state="mismatch", target="synthetic", failed=failed))
        for name, reason in failures.items():
            print(f"{name} — {reason}. Expected {CASES[name][-1]!r}, got {replies[name]!r}.")
    else:
        check(0, dict(state="examples-match", target="synthetic", examples=len(draft["examples"])))

    # A stale last input invalidates the whole report, even after a real mismatch.
    last = report["results"][-1]
    last["inputs"] = dict(last["inputs"], base=8)
    check(1, dict(state="invalid", message=f"Different inputs for example {last['id']}. "
                  "Report used base=8, spec requires base=16."))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    commands = [[*node, SPEC / "check.mjs"]]
    if args.native:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            parser.error(f"Missing local checker at {binary}")
        commands.append([binary, "spec", "check"])

    formats = {2: "b", 8: "o", 16: "x"}
    good = {name: format(value, f"#0{width + 2}{formats[base]}")
            for name, (value, base, width, _) in CASES.items()}
    mistakes = {**good, "binary": "0b0101", "binary-padded": "0b0101",
                "octal-padded": "0x0010", "zero": "0x00", "zero-padded": "0x000"}
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job-158-") as folder:
        replay(commands, Path(folder), good, {})
        print(f"All {len(good)} plain and padded conversions matched.")
        padding = "wrong number of leading zeros"
        replay(commands, Path(folder), mistakes, {
            "binary": (padding, [0, 3, 4, 5]),
            "binary-padded": (padding, [0, 4, 5, 6, 7]),
            "octal-padded": ("wrong base prefix", [2]),
            "zero": (padding, [0]),
            "zero-padded": (padding, [0, 6]),
        })
    print("Both stale reports were rejected.")
    print("Native and reference agreed." if args.native else "Reference only.")


if __name__ == "__main__":
    main()
