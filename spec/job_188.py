"""Run python3 -I spec/job_188.py to check src/job_159.rs with the Spec reference.

Add --native to replay the same files with .scratch/target/debug/blasto.
"""

import argparse
import json
import os
import subprocess
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / ".scratch"
MAX_COUNT = 2**32 - 1
SLOTS = ("first", "second", "third", "fourth")

# Each call starts fresh. Expected lists are independent of the Rust helper.
CASES = [
    ("one-past", [1, 2, 3], 4, [2, 3, 1]),
    ("many-turns", [1, 2, 3], 8, [3, 1, 2]),
    ("whole-turns", [1, 2, 3], 6, [1, 2, 3]),
    ("maximum", [1, 2, 3, 4], MAX_COUNT, [4, 1, 2, 3]),
    ("single", [7], 12, [7]),
    ("empty", [], 4, []),
    ("empty-maximum", [], MAX_COUNT, []),
]


def build_runner(work):
    # Pass only the original count and elements to the existing implementation.
    source = """
#[path = "src/job_159.rs"]
mod rotation;
fn main() {
    let mut args = std::env::args().skip(1);
    let count = args.next().unwrap().parse().unwrap();
    let mut items: Vec<u32> = args.map(|n| n.parse().unwrap()).collect();
    rotation::rotate_left(&mut items, count);
    println!("{items:?}");
}
"""
    binary = work / "rotate"
    subprocess.run(["rustc", "--edition=2021", "-o", binary, "-"], cwd=ROOT,
                   input=source, text=True, check=True, timeout=30,
                   env={**os.environ, "TMPDIR": str(work)})
    return binary


def state(items):
    # Spec v4 stores integer fields. The separate length distinguishes [] from [0].
    return dict(zip(SLOTS, items + [0] * (len(SLOTS) - len(items)), strict=True))


def replay(work, checkers):
    runner = build_runner(work)
    interface = {
        "version": 4, "operation": "list.rotate-left.v1", "revision": 1,
        "state": {slot: {"min": 0, "max": 9, "unit": "value"} for slot in SLOTS},
        "actions": {"rotate": {"count": {"min": 0, "max": MAX_COUNT, "unit": "places"}}},
        "output": {"min": 0, "max": len(SLOTS), "unit": "items"},
    }
    examples, results = [], []
    for name, items, count, expected in CASES:
        actual = json.loads(subprocess.check_output([runner, str(count), *map(str, items)], timeout=5))
        if actual != expected:
            raise AssertionError(f"{name} expected {expected}, got {actual}")
        start = {"id": name, "initial": state(items)}
        call = {"action": "rotate", "inputs": {"count": count}}
        examples.append({
            **start, "rule": "Wrap left at the list length." if items else "Keep the list empty.",
            "expected": len(items),
            "steps": [{**call, "state": state(expected), "expected": len(expected)}],
        })
        results.append({
            **start, "actual": len(items),
            "steps": [{**call, "state": state(actual), "actual": len(actual)}],
        })

    def save(name, data):
        path = work / name
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def check(code, expected_state, *args):
        replies = []
        for checker, command in checkers.items():
            run = subprocess.run([*command, *args], capture_output=True, timeout=5)
            if run.returncode != code or run.stderr:
                raise AssertionError(f"{checker} expected exit {code}, got {run.returncode}: "
                                     f"{run.stdout!r} {run.stderr!r}")
            reply = json.loads(run.stdout)
            if reply.get("state") != expected_state:
                raise AssertionError(f"{checker} expected {expected_state}, got {reply}")
            replies.append(reply)
        if replies[0] != replies[-1]:
            raise AssertionError(f"Native and reference disagree on {args}")
        return replies[0]

    draft = {**interface, "purpose": "Check oversized left rotations.", "examples": examples}
    spec = save("rotation.blastospec", draft)

    def report(name, rows, code, expected_state):
        path = save(name, {**interface, "target": "rust", "results": rows})
        return check(code, expected_state, spec, "--results", path, "--target", "rust")

    matched = report("measured.json", results, 0, "examples-match")
    if matched["examples"] != len(CASES):
        raise AssertionError("Incomplete rotation check")

    # A no-op preserves length. A phantom zero preserves the padded slots.
    wrong = deepcopy(results)
    mistakes = {"one-past": [1, 2, 3], "empty": [0]}
    for row in wrong:
        if row["id"] in mistakes:
            items = mistakes[row["id"]]
            row["steps"][0].update(state=state(items), actual=len(items))
    mismatch = report("wrong.json", wrong, 4, "mismatch")
    if [(m["id"], m["step"]) for m in mismatch["mismatches"]] != [("empty", 1), ("one-past", 1)]:
        raise AssertionError("Expected both wrong rotations to fail at step 1")

    # A count of 1 yields the same order as 4, but describes a different call.
    stale = deepcopy(results)
    stale[0]["steps"][0]["inputs"]["count"] = 1
    report("stale.json", stale, 1, "invalid")

    # Check the count itself before any report is supplied.
    for label, count in [("negative", -1), ("fraction", 1.5), ("boolean", True), ("overflow", MAX_COUNT + 1)]:
        invalid = deepcopy(draft)
        invalid["examples"][0]["steps"][0]["inputs"]["count"] = count
        check(1, "invalid", save(f"{label}.blastospec", invalid), "--plan")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], timeout=5).startswith(b"v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = {"reference": [*node, ROOT / "spec/check.mjs"]}
    if args.native:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            parser.error("--native requires .scratch/target/debug/blasto")
        checkers["native"] = [binary, "spec", "check"]
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job-188-") as directory:
        replay(Path(directory), checkers)
    print(f"{len(CASES)} Rust rotations matched. Both wrong results failed.")
    print("Rejected a stale count and four invalid drafts with " + " and ".join(checkers) + ".")
