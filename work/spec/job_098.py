"""Run with python3 -I spec/job_098.py. Add --native to also check a local debug build."""

import argparse
import json
import subprocess
from copy import deepcopy
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / ".scratch"


def replay(checkers, directory):
    # Simulate the old SQLite price and a malformed Python report independently.
    saved = ROOT / "spec/catalog-results.json"
    python = json.loads(saved.read_text(encoding="utf-8"))
    sqlite = deepcopy(python)
    sqlite["target"] = "sqlite"
    free = sqlite["results"][1]
    last = python["results"][-1]
    if free["id"] != "item-2" or free["actual"] != 0:
        raise AssertionError("Expected the free sample second in the catalog fixture.")
    if last["id"] != "item-3" or last["actual"] != {"missing": True}:
        raise AssertionError("Expected the missing price last in the catalog fixture.")
    free["actual"] = 200
    last["actual"] = None

    files = {target: directory / f"{target}.json" for target in ("sqlite", "python")}
    files["sqlite"].write_text(json.dumps(sqlite), encoding="utf-8")
    files["python"].write_text(json.dumps(python), encoding="utf-8")

    def compare(source, candidate, code, expected):
        pair = [source, files[source], candidate, files[candidate]]
        for checker in checkers:
            result = subprocess.run(
                [*checker, "spec/catalog.blastospec", "--compare", *pair],
                cwd=ROOT, capture_output=True, text=True, timeout=5,
            )
            label = f"{checker[0]} {source} → {candidate}"
            if result.returncode != code or result.stderr:
                raise AssertionError(f"{label} expected exit {code} and empty stderr, got exit {result.returncode}")
            reply = json.loads(result.stdout)
            if reply != expected:
                raise AssertionError(f"{label} unexpected output for {expected['state']}")
        return reply

    orders = [("sqlite", "python"), ("python", "sqlite")]
    for source, candidate in orders:
        compare(source, candidate, 1, {
            "state": "invalid", "message": "item-3 needs a whole number from 0 to 4294967295.",
        })

    # The saved report restores only the missing marker. Keep the wrong price.
    files["python"] = saved
    prices = {"sqlite": 200, "python": 0}
    replies = {}
    for source, candidate in orders:
        replies[source] = compare(source, candidate, 4, {
            "state": "mismatch", "sourceTarget": source, "candidateTarget": candidate,
            "mismatches": [{"id": "item-2", "inputs": {"item": 2}, "expected": 0,
                            "source": prices[source], "candidate": prices[candidate]}],
        })
    return replies["sqlite"]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true", help="also run .scratch/target/debug/blasto")
    args = parser.parse_args()
    node = ["node"]
    if subprocess.check_output(["node", "--version"], text=True).startswith("v20."):
        node.append("--harmony-json-parse-with-source")
    checkers = [[*node, "spec/check.mjs"]]
    if args.native:
        checkers.append([SCRATCH / "target/debug/blasto", "spec", "check"])
    SCRATCH.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=SCRATCH, prefix="job_098-") as work:
        print(json.dumps(replay(checkers, Path(work))))
