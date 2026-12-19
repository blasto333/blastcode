"""Score reviewed records in isolated containers. Never contacts a model."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import study


def jobs():
    requests = dict(study.verify())
    for skill, item, original in study.tasks():
        for arm in study.ARMS:
            name = study.key(skill, item) + "/" + arm
            task = study.paired(skill, item, original, arm)
            yield name, study.sha(study.pack(requests[name])), skill, arm, task, item


def match(job, row):
    name, digest = job[:2]
    if row["name"] != name or row["request_sha256"] != digest:
        raise ValueError(f"Unmatched record for {name}")
    if row["finish"] not in ("stop", "length"):
        raise ValueError(f"Unexpected finish reason for {name}")


def evaluate(job, row, binaries, *, first_only=False):
    match(job, row)
    _, _, skill, arm, task, _ = job
    row = {k: v for k, v in row.items() if k not in ("score", "corrected")}
    if skill in ("read", "lists"):
        row["score"] = score.reading(task, row)
    elif skill == "repair":
        row["score"] = score.repair(binaries[arm], task, row, row["review"])
    else:
        cli = binaries[arm]
        first = score.writing(cli, task, row, row["review"])
        row["score"] = first
        if not first_only and "suggestion" in first:
            row["corrected"] = score.corrected(cli, task, first["suggestion"], row["copy_review"])
    return row


def replay(records, binaries, first_only):
    """Use --first-only for a fresh batch, then inspect edits before correction."""
    planned = {job[0]: job for job in jobs()}
    seen = set()
    for row in records:
        name = row["name"]
        if name in seen:
            raise ValueError(f"Duplicate record: {name}")
        match(planned[name], row)
        seen.add(name)
    with ThreadPoolExecutor(max_workers=2) as pool:
        def run(row):
            return evaluate(planned[row["name"]], row, binaries, first_only=first_only)
        for row in pool.map(run, records):
            print(study.pack(row), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reviewed", type=Path, required=True,
                        help="JSONL inspected for safety and task structure before execution")
    parser.add_argument("--first-only", action="store_true")
    parser.add_argument("current", type=Path)
    parser.add_argument("var", type=Path)
    args = parser.parse_args()
    replies = [json.loads(line) for line in args.reviewed.read_bytes().splitlines()]
    replay(replies, {"current": args.current, "var": args.var}, args.first_only)
