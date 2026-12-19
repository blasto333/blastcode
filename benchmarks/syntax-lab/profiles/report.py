"""Audit saved profiles offline. No inference, compilation or execution of answers."""
from collections import Counter
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import execute
import infer

IDENTITY = ("model", "profile", "id", "skill")
TOKENS = ("prompt_tokens", "completion_tokens")


def require(condition, where):
    if not condition:
        raise ValueError(f"Inconsistent profile evidence: {where}")


def unique(items):
    result = {}
    for name, value in items:
        require(name not in result, f"duplicate key {name}")
        result[name] = value
    return result


def lines(path):
    return [json.loads(line, object_pairs_hook=unique) for line in path.read_bytes().splitlines()]


def key(row):
    return "/".join(row[k] for k in IDENTITY)


def check_replay(row, saved, task):
    """Check the cleaned source, gates, target statuses and exact output of all five calls."""
    name, profile = key(row), row["profile"]
    source = execute.clean(row["text"])
    header = source.partition("\n")[0] == task["header"][profile]
    if row["finish"] != "stop":
        reason = "unfinished"
    elif not header:
        reason = "header"
    elif len(source.encode()) > 8192:
        reason = "size"
    else:
        # The worker's subset decision and process results are observations.
        reason = saved["reason"]
        require(reason in (None, "syntax", "outside_subset"), name)
    targets = saved["targets"]
    required = {"native", "wasi"} if profile == "blasto" else {"native"}
    require(isinstance(targets, dict) and targets.keys() == (set() if reason else required), name)
    for target in targets.values():
        require(target.keys() == {"build_status", "status", "stdout"}, name)
        require(type(target["build_status"]) is int and isinstance(target["stdout"], str), name)
        if target["build_status"] == 0:
            require(type(target["status"]) is int, name)
        else:
            require(target["status"] is None and target["stdout"] == "", name)

    built = bool(targets) and all(t["build_status"] == 0 for t in targets.values())
    completed = built and all(t["status"] == 0 for t in targets.values())
    expected = [f"{n}\n" for _, n in task["cases"]]
    outputs = [t["stdout"].splitlines(keepends=True) for t in targets.values()]
    passed = sum(all(i < len(out) and out[i] == want for out in outputs)
                 for i, want in enumerate(expected)) if completed else 0
    behavior = completed and all(t["stdout"] == "".join(expected) for t in targets.values())
    disagreement = "wasi" in targets and targets["native"] != targets["wasi"]
    checked = {k: row[k] for k in (*IDENTITY, "finish")}
    checked.update(source_sha256=infer.digest(source.encode()), header_match=header,
                   eligible=reason is None, reason=reason, built=built, passed=passed,
                   behavior=behavior, disagreement=disagreement)
    require(saved.keys() == checked.keys() | {"targets"}, name)
    for field, value in checked.items():
        require(type(saved[field]) is type(value) and saved[field] == value, f"{name} {field}")
    return source


def check_controls(controls, tasks):
    for row, saved in zip(execute.controls(tasks), controls, strict=True):
        check_replay(row, saved, tasks[row["id"]])
        require(saved["built"] and not saved["disagreement"]
                and all(t["status"] == 0 for t in saved["targets"].values())
                and saved["behavior"] == (row["skill"] == "intact"), key(row))


def score(row, task, runs, reviews):
    name, skill = key(row), row["skill"]
    stopped = row["finish"] == "stop"
    if skill == "read":
        return None if stopped and row["text"] == str(task["cases"][3][1]) else (
            "output" if stopped else "unfinished")
    require(name in runs and name in reviews, name)
    saved, review = runs[name], reviews[name]
    source = check_replay(row, saved, task)
    require(review.keys() == {"source_sha256", "follows", "reason"}
            and review["source_sha256"] == saved["source_sha256"]
            and type(review["follows"]) is bool and isinstance(review["reason"], str)
            and (review["follows"] or review["reason"].strip()), f"{name} review")
    if not stopped:
        return "unfinished"
    if skill == "repair":
        return None if source == task["source"][row["profile"]] else "not_exact"
    if not saved["behavior"]:
        if saved["reason"] or not saved["built"]:
            return saved["reason"] or "build"
        return "runtime" if any(t["status"] for t in saved["targets"].values()) else "output"
    return None if review["follows"] else "structure"


def summarize_skill(rows, skill, runs):
    correct = [row["id"] for row, failure in rows if failure is None]
    failures = Counter(failure for _, failure in rows if failure is not None)
    result = dict(total=len(rows), correct=len(correct), failed=sum(failures.values()),
                  correct_ids=correct, failures=dict(failures))
    result.update({k: sum(r[k] for r, _ in rows) for k in TOKENS})
    if skill != "read":
        saved = [runs[key(r)] for r, _ in rows]
        result.update(built=sum(r["built"] for r in saved), cases=5 * len(saved),
                      passed=sum(r["passed"] for r in saved), behavior=sum(r["behavior"] for r in saved),
                      behavior_ids=[r["id"] for r in saved if r["behavior"]],
                      disagreement=[r["id"] for r in saved if r["disagreement"]])
    return result


def audit(records, controls, replays, reviews):
    pins = infer.verify()
    models = json.loads((HERE / "models.json").read_bytes(), object_pairs_hook=unique)
    tasks = unique((t["id"], t) for t in json.loads((HERE / "tasks.json").read_bytes()))
    require(all(len(t["cases"]) == 5 for t in tasks.values()), "expected five cases per task")
    check_controls(controls, tasks)
    runs = unique((key(row), row) for row in replays)
    require(len(runs) == 288 and reviews.keys() == runs.keys(), "replay and review keys")
    requests = (dict(model=m, **pin) for m in models for pin in pins["requests"][m])
    groups = {m: {p: {s: [] for s in infer.LIMITS} for p in infer.PROFILES} for m in models}
    for row, request in zip(records, requests, strict=True):
        name = key(request)
        require(row.keys() == request.keys() | {"finish", "text", *TOKENS}
                and all(row[k] == v for k, v in request.items()), name)
        require(isinstance(row["text"], str) and row["finish"] in ("stop", "length"), name)
        require(all(type(row[k]) is int and row[k] >= 0 for k in TOKENS)
                and row["completion_tokens"] <= infer.LIMITS[row["skill"]], name)
        failure = score(row, tasks[row["id"]], runs, reviews)
        groups[row["model"]][row["profile"]][row["skill"]].append((row, failure))

    for profiles in groups.values():
        for skills in profiles.values():
            for skill, rows in skills.items():
                skills[skill] = summarize_skill(rows, skill, runs)
        for profile in ("python", "rust"):
            for skill, result in profiles[profile].items():
                before = set(profiles["blasto"][skill]["correct_ids"])
                after = set(result["correct_ids"])
                result.update(gained=sorted(after - before), lost=sorted(before - after))
    return dict(attempts=len(records), controls=len(controls), runs=len(runs), models=groups)


def summarize(directory=HERE):
    reviews = json.loads((directory / "review.json").read_bytes(), object_pairs_hook=unique)
    return audit(lines(directory / "records.jsonl"), lines(directory / "controls.jsonl"),
                 lines(directory / "runs.jsonl"), reviews)


if __name__ == "__main__":
    print(json.dumps(summarize(), indent=2))
