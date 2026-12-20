"""Compare complete sets of scored replies. No models, compilers or generated code."""
import argparse
from collections import defaultdict
import csv
from itertools import combinations
import json
import math
from pathlib import Path
import sys

from collect import ARMS, CONTEXT, HERE, LIMITS, MODELS, digest, request, verify
from tasks import tasks

PAIRS = list(combinations(ARMS, 2))
COSTS = ("batch_seconds", "mean_seconds", "prompt_tokens", "completion_tokens")


def metrics(skill):
    return ("correct",) if skill == "read" else ("compiled", "behavior", "types", "names", "correct")


def totals(skill, by_id):
    rows = by_id.values()
    elapsed = {r["batch_seconds"] for r in rows}
    if len(elapsed) != 1:
        raise ValueError("Expected one batch per arm and skill")
    counts = {key: sum(r[key] for r in rows) for key in metrics(skill)}
    return dict(tasks=len(rows), **counts,
                unfinished=sum(r["finish_reason"] != "stop" for r in rows),
                batch_seconds=elapsed.pop(),
                mean_seconds=round(sum(r["seconds"] for r in rows) / len(rows), 6),
                prompt_tokens=sum(r["prompt_tokens"] for r in rows),
                completion_tokens=sum(r["completion_tokens"] for r in rows))


def compare(skill, arms):
    counts = {arm: totals(skill, arms[arm]) for arm in ARMS}
    paired = {}
    for before, after in PAIRS:
        a, b = arms[before], arms[after]
        changes = {}
        for key in metrics(skill):
            changes[key] = dict(gained=sorted(i for i in a if b[i][key] and not a[i][key]),
                                lost=sorted(i for i in a if a[i][key] and not b[i][key]))
        changes["delta"] = {key: round(counts[after][key] - counts[before][key], 6) for key in COSTS}
        paired[f"{before}->{after}"] = changes
    return dict(totals=counts, paired=paired)


def summarize(rows, stamp):
    suite = {t["id"]: t for t in tasks()}
    groups = defaultdict(dict)
    models = set()
    for row in rows:
        model, arm, key = row["model"], row["arm"], row["id"]
        if model not in MODELS or arm not in ARMS or key not in suite:
            raise ValueError("Unknown model, arm or task")
        skill = suite[key]["skill"]
        if (row["skill"] != skill or row["manifest_sha256"] != stamp or
                row["prompt_sha256"] != digest(request(model, arm, suite[key]))):
            raise ValueError(f"Unmatched request for {model}/{arm}/{key}")
        if any(type(row[k]) is not bool for k in metrics(skill)):
            raise ValueError(f"Expected boolean scores for {key}")
        if row["finish_reason"] != "stop" and any(row[k] for k in metrics(skill)):
            raise ValueError(f"Unfinished reply passed for {key}")
        if skill != "read" and (
                (not row["compiled"] and any(row[k] for k in ("behavior", "types", "names"))) or
                row["correct"] != all(row[k] for k in ("compiled", "behavior", "types", "names"))):
            raise ValueError(f"Inconsistent pass for {key}")
        if (not all(math.isfinite(row[k]) and row[k] >= 0 for k in ("batch_seconds", "seconds"))
                or row["seconds"] > row["batch_seconds"]
                or any(type(row[k]) is not int or row[k] < 0 for k in ("prompt_tokens", "completion_tokens"))
                or row["prompt_tokens"] + LIMITS[skill] > CONTEXT
                or row["completion_tokens"] > LIMITS[skill]):
            raise ValueError(f"Invalid timings or tokens for {key}")
        batch = groups[model, skill, arm]
        if key in batch:
            raise ValueError(f"Duplicate score for {model}/{arm}/{key}")
        batch[key] = row
        models.add(model)
    if not models:
        raise ValueError("No scores")
    results = {}
    for model in sorted(models):
        results[model] = {}
        for skill in LIMITS:
            ids = {key for key, t in suite.items() if t["skill"] == skill}
            arms = {arm: groups[model, skill, arm] for arm in ARMS}
            if any(batch.keys() != ids for batch in arms.values()):
                raise ValueError(f"Incomplete comparison for {model}/{skill}")
            results[model][skill] = compare(skill, arms)
    return dict(manifest_sha256=stamp, missing_models=sorted(MODELS.keys() - models), models=results)


def markdown(report):
    if report["missing_models"]:
        print("Missing models include " + ", ".join(report["missing_models"]) + ".\n")
    print("Each score counts complete successes. Each arrow shows tasks gained / lost.\n")
    print("| Model | Skill | Tasks | Current | Syntax | Familiar | Current → Syntax | Current → Familiar | Syntax → Familiar |")
    print("|---|---|---:|---:|---:|---:|---:|---:|---:|")
    for model, skills in report["models"].items():
        for skill, result in skills.items():
            counts = result["totals"]
            cells = [model, skill, str(counts["current"]["tasks"])]
            cells.extend(str(counts[arm]["correct"]) for arm in ARMS)
            for pair in result["paired"].values():
                changes = pair["correct"]
                cells.append(f"+{len(changes['gained'])} / −{len(changes['lost'])}")
            print("| " + " | ".join(cells) + " |")


def table(report):
    fields = ["model", "skill", "arm", "tasks", "correct", "compiled", "behavior", "types",
              "names", "unfinished", *COSTS]
    writer = csv.DictWriter(sys.stdout, fieldnames=fields, lineterminator="\n")
    writer.writeheader()
    for model, skills in report["models"].items():
        for skill, result in skills.items():
            for arm, counts in result["totals"].items():
                writer.writerow(dict(model=model, skill=skill, arm=arm, **counts))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scores", nargs="+", type=Path)
    parser.add_argument("--manifest", type=Path, default=HERE / "manifest.json")
    formats = parser.add_mutually_exclusive_group()
    formats.add_argument("--markdown", action="store_true")
    formats.add_argument("--csv", action="store_true")
    args = parser.parse_args()
    rows = (json.loads(line) for path in args.scores for line in path.read_bytes().splitlines())
    report = summarize(rows, verify(args.manifest))
    if args.markdown:
        markdown(report)
    elif args.csv:
        table(report)
    else:
        print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
