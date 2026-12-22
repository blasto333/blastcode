"""Replay saved website reports with two independent late errors.

Run with python3 -I spec/job_048.py. A local debug build made with
CARGO_TARGET_DIR=.scratch/target is checked alongside the reference.
"""

import json
import subprocess
from itertools import product
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "spec" / "website"
SCRATCH = ROOT / ".scratch"
NATIVE = SCRATCH / "target" / "debug" / "blasto"


def variants(folder, name, operation, target, ids, wrong, late_error):
    report = json.loads((SITE / f"{name}-results.json").read_bytes())
    # Pin all public fields independently of the report, including the skipped IDs.
    item = dict(file="valid", operation=operation, revision=1, target=target)
    for state in ("examples-match", "mismatch", "invalid"):
        check = dict(item, report=state, passed=ids, failed=[], skipped=[])
        if state == "mismatch":
            report["results"][0]["actual"] = wrong
            check.update(passed=ids[1:], failed=ids[:1])
        if state == "invalid":
            # Keep the earlier mismatch. No partial result should survive.
            report["results"][-1].update(late_error)
            check.update(passed=[], skipped=ids,
                         message="Check this report separately with --results and --target.")
        path = folder / f"private-{name}-{state}.json"
        path.write_text(json.dumps(report), encoding="utf-8")
        yield [SITE / f"{name}.json", "--results", path, "--target", target], check


def unique_fields(pairs):
    # A duplicate key could hide a disclosure from a normal JSON comparison.
    fields = dict(pairs)
    if len(fields) != len(pairs):
        raise ValueError
    return fields


def replay(command, cart, greeting):
    for left, right in product(cart, greeting):
        states = (left[1]["report"], right[1]["report"])
        state, code = next(pair for pair in (
            ("invalid", 1), ("mismatch", 4), ("examples-match", 0)
        ) if pair[0] in states)
        for (first, a), (second, b) in ((left, right), (right, left)):
            result = subprocess.run(
                [*command, *first, "--also", *second, "--json"],
                cwd=ROOT, capture_output=True, timeout=5,
            )
            if result.stderr:
                raise SystemExit("Unexpected checker stderr.")
            if result.returncode != code:
                raise SystemExit("Unexpected checker exit code.")
            # Allow only the complete public summary. Never print captured output.
            summary = json.loads(result.stdout.decode("utf-8"), object_pairs_hook=unique_fields)
            if summary != {"version": 1, "state": state, "checks": [a, b]}:
                raise SystemExit("Unexpected checker stdout.")


def main():
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="private-replay-") as temp:
        cart = list(variants(
            Path(temp), "cart", "website.cart.total.v1", "blasto-browser",
            ["three", "empty", "free", "four"], 87654, {"actual": "private-value-048"},
        ))
        greeting = list(variants(
            Path(temp), "greeting", "website.greeting.status.v1", "blasto-worker",
            ["visit", "override", "post", "head"], 503, {"id": "private-unknown-048"},
        ))
        node = ["node"]
        version = subprocess.run(node + ["--version"], capture_output=True, check=True, timeout=5)
        if version.stdout.startswith(b"v20."):
            node.append("--harmony-json-parse-with-source")
        replay([*node, "spec/check.mjs"], cart, greeting)
        print("Reference grouped replays passed.")
        if NATIVE.is_file():
            replay([NATIVE, "spec", "check"], cart, greeting)
            print("Native grouped replays passed.")
        else:
            print("Native checker unavailable. Native replays skipped.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, IndexError, subprocess.SubprocessError):
        raise SystemExit("Could not complete grouped replay.") from None
