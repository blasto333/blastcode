"""Reconstruct the trial offline. Responses are data, never instructions or filenames."""
from collections import Counter
import json
from pathlib import Path
import statistics
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "compact")]
import report
import study


BASELINES = {"named": "public", "demo": "named", "map": "files",
             "files-list": "files", "map-list": "map"}


def status(row, task, signatures=None):
    text = row["text"]
    reading = row["arm"] in study.READ
    if reading:
        valid = len(text.removesuffix("\n").split("\n")) == len(task["expected"].split("\n"))
        hit = report.exact(text, task["expected"])
    else:
        valid = text.strip() in study.options(task, signatures)
        hit = text.strip() == task["id"] + ".blasto"
    return row["finish"] == "stop" and valid, row["finish"] == "stop" and hit


def scores(model, rows):
    if study.frozen() != study.load("design.json"):
        raise ValueError("Changed model, prompt or fixtures")
    return summarize(rows, study.requests(model, study.ARMS), study.load("read.json"), study.load("signatures.json"))


def summarize(rows, requests, programs, signatures):
    tasks = {t["id"]: t for t in programs}
    totals = {a: Counter() for a in study.ARMS}
    correct = {a: set() for a in study.ARMS}
    times = {a: [] for a in study.ARMS}
    for row, (info, _) in zip(rows, requests, strict=True):
        report.require(all(row[k] == v for k, v in info.items()), "mismatched request")
        report.require(row["finish"] in ("stop", "length") and isinstance(row["text"], str)
                       and all(type(row[k]) is int and 0 <= row[k] < 100_000_000 for k in
                               ("prompt_tokens", "completion_tokens", "ms")), "reply metadata")
        arm = row["arm"]
        times[arm].append(row["ms"])
        valid, hit = status(row, tasks[row["id"]], signatures)
        totals[arm].update(attempts=1, valid=int(valid), correct=int(hit),
                           unfinished=int(row["finish"] != "stop"),
                           input=row["prompt_tokens"], output=row["completion_tokens"])
        if hit:
            correct[arm].add(row["id"])
    for arm in study.ARMS:
        baseline = BASELINES.get(arm)
        if baseline:
            totals[arm].update(wins=len(correct[arm] - correct[baseline]),
                               losses=len(correct[baseline] - correct[arm]))
    return {arm: dict(**totals[arm], median_ms=statistics.median(times[arm])) for arm in study.ARMS}


def markdown(model, table):
    lines = [f"### {model}", "",
             "| Setting | Right | Format | Cut off | Compare with | Gained | Lost | Input tokens | Output tokens | Median ms |",
             "|---|---:|---:|---:|---|---:|---:|---:|---:|---:|"]
    for label, row in table.items():
        cells = [label, f"{row['correct']}/{row['attempts']}", row["valid"], row["unfinished"],
                 BASELINES.get(label, "–"), row.get("wins", "–"), row.get("losses", "–"), row["input"], row["output"], row["median_ms"]]
        lines.append("| " + " | ".join(map(str, cells)) + " |")
    return "\n".join(lines)


def audit(directory):
    return {model: scores(model, report.load(directory / (model + ".jsonl")))
            for model in study.infer.MODELS}


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--model", choices=list(study.infer.MODELS))
    args = parser.parse_args()
    if args.model:
        print(markdown(args.model, scores(args.model, report.load(args.directory / (args.model + ".jsonl")))))
    else:
        print(json.dumps(audit(args.directory), indent=2))
