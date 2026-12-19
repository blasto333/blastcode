"""Audit and summarize saved observations offline. Never execute an answer."""
from collections import defaultdict
from statistics import median
import math
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import infer


def require(condition, label):
    if not condition:
        raise ValueError(f"Inconsistent trial evidence: {label}")


def unique(items):
    obj = dict(items)
    require(len(obj) == len(items), "repeated field")
    return obj


def load(path):
    return [json.loads(line, object_pairs_hook=unique) for line in path.read_bytes().splitlines()]


def index(rows, fields):
    by_key = {tuple(r[k] for k in fields): r for r in rows}
    require(len(by_key) == len(rows), "duplicate observation")
    return by_key


def exact(text, expected):
    return text in (expected, expected + "\n")


def check_status(result, expected):
    for flag in ("compiled", "names", "params", "tests", "disagreement"):
        require(type(result[flag]) is bool, flag)
    require(type(result["passed"]) is int, "case count")
    if not result["compiled"]:
        require(result["error"] in ("parse", "compile", "unfinished")
                and not any(result[k] for k in ("params", "names", "tests", "disagreement", "passed"))
                and "native" not in result and "wasi" not in result, "rejected answer")
        return False
    require(result["error"] is None, "compiled with error")
    native, wasi = result["native"], result["wasi"]
    for target in (native, wasi):
        require(len(target) == len(expected) and all(
            type(status) is int and type(out) is str for status, out in target), "target results")
    passed = sum(n == w == [0, want + "\n"] for n, w, want in zip(native, wasi, expected, strict=True))
    require(passed == result["passed"] and (native != wasi) == result["disagreement"], "case score")
    return passed == len(expected) and all(result[k] for k in ("names", "params", "tests"))


def validate(reply, run, expected):
    require(run["sha256"] == infer.digest(reply["text"].encode()), "response digest")
    first, after = run["first"], run["after"]
    require((first["error"] == "unfinished") == (reply["finish"] != "stop"), "finish")
    before = check_status(first, expected)
    if after is None:
        return before, before
    require(first["error"] in ("parse", "compile") and after["error"] != "unfinished"
            and isinstance(after["code"], str) and after["code"].strip(), "unexpected edit")
    return before, check_status(after, expected)


def token_counts(rows):
    return dict(tasks=len(rows), unfinished=sum(r["finish"] != "stop" for r in rows),
                prompt=sum(r["prompt_tokens"] for r in rows),
                answer=sum(r["completion_tokens"] for r in rows))


def outcomes(results):
    return dict(compiled=sum(r["compiled"] for r in results),
                types=sum(r["params"] for r in results),
                names=sum(r["names"] for r in results),
                passed_cases=sum(r["passed"] for r in results),
                behavior=sum(r["passed"] == 5 for r in results),
                failed_inline=sum(r["compiled"] and not r["tests"] for r in results),
                disagreements=sum(r["disagreement"] for r in results))


def summarize(records, observations):
    expected = {}
    for model in infer.MODELS:
        for adapted in ([False, True] if model == "qwen15" else [False]):
            for arm, skill, key, body in infer.cells(model, adapted):
                expected[model, arm, key] = (skill, body)
    fields = ("model", "arm", "id")
    replies, runs = index(records, fields), index(observations, fields)
    require(replies.keys() == expected.keys(), "missing or unexpected reply")
    require(runs.keys() == {k for k, (s, _) in expected.items() if s == "write"}, "replay coverage")
    read = {t["id"]: t["expected"] for t in infer.tasks("read")}
    write = {t["id"]: [want for _, want in t["cases"]] for t in infer.tasks("write")}
    groups = defaultdict(list)
    hits = defaultdict(set)
    for identity, (skill, body) in expected.items():
        model, arm, key = identity
        r = replies[identity]
        require(r["skill"] == skill and r["request"] == infer.digest(body), identity)
        require(type(r["text"]) is str and r["finish"] in ("stop", "length")
                and all(type(r[k]) is int for k in ("prompt_tokens", "completion_tokens"))
                and 0 < r["prompt_tokens"] <= 4096 - json.loads(body)["max_tokens"]
                and 0 <= r["completion_tokens"] <= json.loads(body)["max_tokens"], "reply")
        group = (model, skill, arm)
        groups[group].append(r)
        if skill == "read":
            before = after = r["finish"] == "stop" and exact(r["text"], read[key])
        else:
            before, after = validate(r, runs[identity], write[key])
        for stage, correct in (("first", before), ("final", after)):
            if correct:
                hits[group, stage].add(key)

    results = {}
    for group, rows in groups.items():
        model, skill, arm = group
        summary = token_counts(rows)
        if skill == "write":
            attempts = [runs[model, arm, r["id"]] for r in rows]
            summary.update(first=outcomes([a["first"] for a in attempts]),
                           final=outcomes([a["after"] or a["first"] for a in attempts]),
                           edits=sum(a["after"] is not None for a in attempts),
                           fixed=sorted(hits[group, "final"] - hits[group, "first"]))
        if arm != "public":
            other = "public" if arm == "compact" else "compact"
            summary["versus"] = other
        for stage in (("first", "final") if skill == "write" else ("first",)):
            solved = hits[group, stage]
            stats = summary.setdefault(stage, {})
            stats.update(correct=len(solved), tasks=sorted(solved))
            if arm != "public":
                baseline = hits[(model, skill, other), stage]
                stats.update(gained=sorted(solved - baseline), lost=sorted(baseline - solved))
        results.setdefault(model, {}).setdefault(skill, {})[arm] = summary
    return results


def audit():
    infer.verify()
    refs = index(load(HERE / "controls.jsonl"), ("arm", "id"))
    for skill in ("read", "write"):
        for task in infer.tasks(skill):
            run = refs.pop((skill, task["id"]))
            expected = [task["expected"]] if skill == "read" else [v for _, v in task["cases"]]
            require(run["model"] == "reference" and run["after"] is None
                    and run["sha256"] == infer.digest(task["source"].encode())
                    and check_status(run["first"], expected), "reference")
    require(not refs, "extra controls")
    reviewed = (HERE / "reviewed.sha256").read_text().splitlines()
    for line, file in zip(reviewed, ("records.jsonl", "edits.jsonl"), strict=True):
        require(line.split() == [infer.digest((HERE / file).read_bytes()), file], "reviewed file")
    records = load(HERE / "records.jsonl")
    runs = load(HERE / "runs.jsonl")
    times = defaultdict(list)
    for row, timing in zip(records, load(HERE / "server-times.jsonl"), strict=True):
        require(all(timing[k] == row[k] for k in ("model", "arm", "id")) and
                timing["tokens"] == row["completion_tokens"] and
                0 < timing["generation_ms"] <= timing["total_ms"] < 300_000, "server time")
        times["adapter" if row["arm"] == "adapter" else row["model"]].append(timing)
    edits = [dict(model=r["model"], arm=r["arm"], id=r["id"], sha256=r["sha256"],
                  code=r["after"]["code"]) for r in runs if r["after"] is not None]
    require(edits == load(HERE / "edits.jsonl"), "edited copies")
    results = summarize(records, runs)
    for name, group in times.items():
        values = sorted(t["total_ms"] for t in group)
        tokens = sum(t["tokens"] for t in group)
        results.setdefault("server_time", {})[name] = dict(
            requests=len(values), median_ms=round(median(values)), p95_ms=round(values[math.ceil(.95*len(values))-1]),
            seconds=round(sum(values)/1000, 1), output_tokens_per_second=round(tokens*1000/sum(values), 2))
    return results


if __name__ == "__main__":
    print(json.dumps(audit(), indent=2))
