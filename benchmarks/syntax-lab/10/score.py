"""Audit the paired counts offline. Neither a model nor a compiler is invoked."""
import argparse
import json
from math import sqrt
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from measure import candidate, checked_review, code, patch, records
from plan import ARMS, HERE, LIMITS, cases, dialect, digest, file_hash, frozen, inventory


def wilson(hits, n):
    z = 1.96
    center = (hits + z*z/2) / (n + z*z)
    radius = z * sqrt(hits*(n-hits)/n + z*z/4) / (n + z*z)
    return [round(center - radius, 4), round(center + radius, 4)]


def reading_match(text, expected):
    return text in (expected, expected + "\n")


def shifts(actual, variants, reading=False):
    return [delta for delta, value in variants.items()
            if (reading_match(actual, value.removesuffix("\n")) if reading else actual == value)]


def score(rec, row, offsets, review, runs):
    arm, skill, answer = rec["arm"], rec["skill"], rec["answer"]
    item = dict(id=rec["id"], arm=arm, passed=False, failure=None, off_by_one={})
    if rec["finish"] != "stop":
        item["failure"] = "unfinished"
        return item
    if skill == "reading":
        item["passed"] = reading_match(answer, row["expected"])
        if not item["passed"]:
            item["failure"] = "output"
            for delta in shifts(answer, offsets.get("0", {}), True):
                item["off_by_one"][delta] = [0]
        return item

    key = rec["request"]
    item.update(built=False, inputs_passed=0, inclusive="..=" in answer)
    if key in review["unsafe"]:
        item["failure"] = "unsafe"
        return item
    try:
        source = candidate(rec, row)
    except ValueError as error:
        item["failure"] = "rejected"
        item["reason"] = str(error)
        return item
    if skill == "repair":
        original = dialect.convert(row["source"], "dots", arm)
        item["exact"] = patch(original, arm, code(answer)) == original
    result = runs.pop(key)
    if result["source_sha256"] != digest(source):
        raise ValueError("execution source mismatch")
    targets = [result[t] for t in ("native", "wasi")]
    if not result["check"] or not all(t["build"] for t in targets):
        item["failure"] = result["error"] or "build"
        return item
    item["built"] = True
    expected_main = row["source"].split(" {", 1)[0]
    if result["signatures"].get("main") != expected_main:
        item["failure"] = "signature"
    elif not dialect.bounds(source, "dots") or key in review["loop_does_not_do_work"]:
        item["failure"] = "loop"
    elif any(t["tests"] is False for t in targets):
        item["failure"] = "tests"
    for i, ((_, expected), native, wasi) in enumerate(zip(
            cases(row), targets[0]["runs"], targets[1]["runs"], strict=True)):
        if native != wasi:
            item["failure"] = "target disagreement"
        elif native["status"] != 0:
            item["failure"] = "runtime"
        elif native["stdout"] == expected + "\n":
            item["inputs_passed"] += 1
        else:
            item["failure"] = item["failure"] or "output"
            for delta in shifts(native["stdout"], offsets.get(str(i), {})):
                item["off_by_one"].setdefault(delta, []).append(i)
    item["passed"] = item["failure"] is None
    return item


def summary(skill, arm, items, predictions):
    group = [x for x in items if x["arm"] == arm]
    replies = [x for x in predictions if x["arm"] == arm and x["skill"] == skill]
    prompt = sum(x["prompt"] for x in replies)
    completion = sum(x["completion"] for x in replies)
    successes = sum(x["passed"] for x in group)
    stats = dict(n=len(group), successes=successes, wilson95=wilson(successes, len(group)),
                 prompt_tokens=prompt, completion_tokens=completion,
                 tokens_per_success=round((prompt + completion)/successes, 2) if successes else None,
                 off_by_one_ids=[x["id"] for x in group if x["off_by_one"]])
    if skill != "reading":
        stats.update(built=sum(x.get("built", False) for x in group),
                     inputs_passed=sum(x.get("inputs_passed", 0) for x in group),
                     inclusive_ids=[x["id"] for x in group if x.get("inclusive")])
    if skill == "repair":
        stats["exact"] = sum(x.get("exact", False) for x in group)
    return stats


def results():
    plan = frozen()
    review = checked_review()
    data = inventory()[1]
    offsets = json.loads((HERE / "offsets.json").read_text())
    predictions = list(records())
    observations = (HERE / "executions.jsonl").read_text().splitlines()
    runs = {run["request"]: run for run in map(json.loads, observations)}
    if len(runs) != len(observations):
        raise ValueError("duplicate execution")
    groups = {}
    for skill in LIMITS:
        items = [score(r, data[r["id"]][1], offsets[r["id"]], review, runs)
                 for r in predictions if r["skill"] == skill]
        dots, call = [{x["id"] for x in items if x["arm"] == a and x["passed"]} for a in ARMS]
        groups[skill] = {
            **{a: summary(skill, a, items, predictions) for a in ARMS},
            "gains": sorted(call - dots), "losses": sorted(dots - call),
            "both": sorted(call & dots), "neither": sorted({x["id"] for x in items} - call - dots),
            "scores": items,
        }
    if runs:
        raise ValueError("unexpected execution")
    census = {}
    for kind in ("reading", "writing"):
        suites = [v for path, v in plan["suites"].items() if ("reading" in path) == (kind == "reading")]
        census[kind] = dict(rows=sum(v["rows"] for v in suites),
                            excluded={reason: sum(v["excluded"][reason] for v in suites)
                                      for reason in ("no_source", "no_range", "inclusive")})
    changes = [len(g["gains"]) - len(g["losses"]) for g in groups.values()]
    increased = any(len(g["range"]["off_by_one_ids"]) > len(g["dots"]["off_by_one_ids"])
                    for g in groups.values())
    decision = "defer"
    if not review["unsafe"] and not any(item["failure"] in ("target disagreement", "unfinished")
                                       for g in groups.values() for item in g["scores"]):
        if max(changes) <= 0 or sum(c < 0 for c in changes) >= 2:
            decision = "keep"
        elif sum(c > 0 for c in changes) >= 2 and min(changes) >= 0 and not increased:
            decision = "advance for independent confirmation"
    return dict(decision=decision, protocol_sha256=file_hash(HERE / "protocol.json"),
                records_sha256=review["records_sha256"], executions_sha256=file_hash(HERE / "executions.jsonl"),
                model=plan["model"], compiler_and_data=plan["compiler_and_data"],
                environment=dict(blasto="0.4.0 source", rust="1.88.0", node="24.22.3", python="3.12.14",
                                 docker="29.9.2", cpu="AMD EPYC 9V74", targets=["Linux x86_64", "wasm32-wasip1"]),
                census=census, families=len({item["family"] for item in plan["items"].values()}),
                compiler_corrections=0, model_retries=0, skills=groups)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--save", action="store_true")
    args = parser.parse_args()
    path = HERE / "results.json"
    actual = results()
    if args.save:
        with path.open("x") as out:
            json.dump(actual, out, indent=2)
            out.write("\n")
    if actual != json.loads(path.read_text()):
        raise ValueError("published scores differ")
    for name, group in actual["skills"].items():
        print(name, {a: group[a]["successes"] for a in ARMS}, "+", group["gains"], "-", group["losses"])
