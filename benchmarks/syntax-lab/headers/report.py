"""Audit both locked writing rounds offline. Never execute answers or contact a model."""
import argparse
import json
from pathlib import Path
import re
from runpy import run_path

HERE = Path(__file__).resolve().parent
exp = run_path(str(HERE / "experiment.py"))
source = run_path(str(exp["BENCH"] / "score.py"))["source"]
digest = exp["digest"]
ARMS = ("free", "headers")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def outcomes(target, cases):
    if "error" in target:
        require(set(target) == {"error"} and target["error"] in ("compile", "parse"), "Invalid failure")
        return [False] * len(cases)
    outputs = target["outputs"]
    require(len(outputs) == len(cases) == 5 and type(target.get("inline_pass", True)) is bool,
            "Incomplete target")
    return [result == [0, expected + "\n"] for result, (_, expected) in zip(outputs, cases)]


def score(task, answer, run, review):
    usage = answer["usage"]
    require(usage["total_tokens"] == usage["prompt_tokens"] + usage["completion_tokens"]
            and 0 <= usage["completion_tokens"] <= 384, "Invalid token count")
    require(answer["finish"] in ("stop", "length"), "Unexpected stop reason")
    finished = answer["finish"] == "stop"
    native, wasi = run["native"], run["wasi"]
    hits = [left and right for left, right in zip(outcomes(native, task["cases"]),
                                                 outcomes(wasi, task["cases"]))]
    built = "outputs" in native and "outputs" in wasi
    require(built == ("functions" in run) == (review is not None), "Missing or stray build review")
    functions = run.get("functions", {})
    main, helper = exp["headers"](task["task"])
    types = re.findall(r": (\w+)", functions.get("main", "")) == task["params"]
    declared = functions.get(task["helper"]) == helper
    signatures = declared and functions == {"main": main, task["helper"]: helper}
    calls = False
    if built:
        calls = review["prints_call"]
        require(type(calls) is bool and (calls or review.get("reason")), "Review the call")
    tests = native.get("inline_pass", True) and wasi.get("inline_pass", True)
    complete = finished and all(hits) and tests and types and signatures and calls
    return dict(finished=finished, built=built, input_types=types, helper=declared,
                signatures=signatures, prints_call=calls, both_cases=sum(hits),
                all_outputs=all(hits), complete=complete, disagreements=native != wasi, **usage)


def tally(rows):
    total = {k: sum(row[k] for row in rows) for k in rows[0]}
    total["attempts"] = len(rows)
    n = total["complete"]
    total["tokens_per_complete"] = round(total["total_tokens"] / n, 2) if n else None
    return total


def audit(confirm=False):
    exp["check"](confirm)
    folder = HERE / "confirm" if confirm else HERE
    records = (folder / "records.jsonl").read_bytes()
    require(digest(records) == (folder / "reviewed.sha256").read_text().strip(), "Unreviewed answers")
    pins = json.loads((folder / "protocol.json").read_bytes())["pins"]["requests"]
    reviews = json.loads((folder / "review.json").read_bytes())
    answers = list(map(json.loads, records.splitlines()))
    runs = list(map(json.loads, (folder / "runs.jsonl").read_bytes().splitlines()))
    tasks = dict(exp["tasks"](confirm))
    order = [(model, pair, arm) for model in exp["MODELS"] for pair in tasks for arm in ARMS]
    require(len(order) == len(answers) == len(runs) == 64, "Expected exactly 64 attempts")
    scores = {}
    for (model, pair, arm), item, result in zip(order, answers, runs):
        key = "/".join((model, arm, pair))
        for row in (item, result):
            require((row["model"], row["pair"], row["arm"]) == (model, pair, arm), key)
        answer = item["answer"]
        require(answer["sha256"] == pins[model][pair][arm], "Wrong request " + key)
        sha = digest(source(answer["text"]).encode())
        require(result["source_sha256"] == sha, "Wrong program " + key)
        review = reviews.pop(key, None)
        if review is not None:
            require(review["source_sha256"] == sha, "Wrong manual review " + key)
        scores[model, pair, arm] = score(tasks[pair], answer, result["run"], review)
    require(not reviews, "Unknown review")
    blocks = ("a", "b") if confirm else ("focus", "fresh")
    summary = {}
    for model in exp["MODELS"]:
        complete = {arm: {p for p in tasks if scores[model, p, arm]["complete"]} for arm in ARMS}
        require(all(scores[model, p, "free"]["prompt_tokens"] == scores[model, p, "headers"]["prompt_tokens"]
                    for p in tasks), "Unmatched prompt counts")
        summary[model] = dict(gains=sorted(complete["headers"] - complete["free"]),
                              losses=sorted(complete["free"] - complete["headers"]))
        for arm in ARMS:
            rows = [scores[model, p, arm] for p in tasks]
            total = tally(rows)
            total["complete_by_group"] = {block: sum(r["complete"] for r in rows[i:i+8])
                                          for block, i in zip(blocks, (0, 8))}
            total["complete_with_text_input"] = sum(
                p in complete[arm] for p, t in tasks.items() if "str" in t["params"])
            summary[model][arm] = total
    files = ("protocol.json", "records.jsonl", "runs.jsonl", "review.json")
    return dict(sha256={f: digest((folder / f).read_bytes()) for f in files}, models=summary)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--confirm", action="store_true")
    args = parser.parse_args()
    print(json.dumps(audit(args.confirm), indent=2))
