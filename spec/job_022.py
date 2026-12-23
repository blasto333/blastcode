"""Replay two synthetic catalog mistakes with python3 -I spec/job_022.py.

Add --native to also check .scratch/target/debug/blasto from this copy.
"""

import argparse
import json
import subprocess
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory


SPEC = Path(__file__).resolve().parent
SCRATCH = SPEC.parent / ".scratch"
MISSING = {"missing": True}


def compare(command, paths, source, candidate, failures):
    args = [SPEC / "catalog.blastospec", "--compare", source, paths[source], candidate, paths[candidate]]
    run = subprocess.run([*command, *args], capture_output=True, text=True, timeout=5)
    reply = json.loads(run.stdout)
    if failures is None:
        # A malformed report must withhold the other report's genuine mismatch.
        if (run.returncode != 1 or set(reply) != {"state", "message"} or
                reply["state"] != "invalid" or not isinstance(reply["message"], str) or not reply["message"]):
            raise AssertionError(f"{source} to {candidate}: expected only an error, got {reply}")
        return

    expected = {"sourceTarget": source, "candidateTarget": candidate}
    if failures:
        code = 4
        # On each mismatched row the synthetic SQLite report says missing and Python says zero.
        observed = {"sqlite": MISSING, "python": 0}
        expected["state"] = "mismatch"
        expected["mismatches"] = [
            {"id": f"item-{item}", "inputs": {"item": item}, "expected": decision,
             "source": observed[source], "candidate": observed[candidate]}
            for item, decision in failures.items()
        ]
    else:
        code = 0
        expected.update(state="examples-match", examples=3)

    # Python's ordinary equality would accept 1 for true and false for 0.
    if run.returncode != code or json.dumps(reply, sort_keys=True) != json.dumps(expected, sort_keys=True):
        raise AssertionError(f"{source} to {candidate}: expected exit {code} and {expected}, "
                             f"got exit {run.returncode} and {reply}")
    return reply


def replay(command):
    python = json.loads((SPEC / "catalog-results.json").read_text(encoding="utf-8"))
    sqlite = deepcopy(python)
    sqlite["target"] = "sqlite"
    sqlite["results"].reverse()
    free = next(row for row in sqlite["results"] if row["id"] == "item-2")
    unknown = next(row for row in python["results"] if row["id"] == "item-3")

    def both(failures):
        with TemporaryDirectory(prefix="catalog-", dir=SCRATCH) as directory:
            paths = {target: Path(directory) / f"{target}.json" for target in ("sqlite", "python")}
            paths["sqlite"].write_text(json.dumps(sqlite), encoding="utf-8")
            paths["python"].write_text(json.dumps(python), encoding="utf-8")
            return (compare(command, paths, "sqlite", "python", failures),
                    compare(command, paths, "python", "sqlite", failures))

    both({})
    free["actual"] = MISSING
    both({2: 0})
    unknown["actual"] = 0
    pair = both({2: 0, 3: MISSING})
    unknown["inputs"]["item"] = 2
    both(None)
    unknown["inputs"]["item"] = 3
    free["actual"] = 0
    both({3: MISSING})

    for invalid in (None, {}, {"missing": False}, {"missing": 1}, {"missing": True, "value": 0}):
        free["actual"] = invalid
        both(None)
    del free["actual"]
    both(None)
    return pair


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true", help="also run the local native checker")
    args = parser.parse_args()
    SCRATCH.mkdir(exist_ok=True)
    node = ["node"]
    if subprocess.check_output(["node", "--version"], text=True, timeout=5).startswith("v20."):
        node.append("--harmony-json-parse-with-source")
    reference = replay([*node, SPEC / "check.mjs"])
    if args.native:
        binary = SCRATCH / "target/debug/blasto"
        if not binary.is_file():
            parser.error(f"Missing native checker at {binary}")
        if replay([binary, "spec", "check"]) != reference:
            raise AssertionError("Native and reference comparisons differ")
    print(json.dumps(reference, indent=2))


if __name__ == "__main__":
    main()
