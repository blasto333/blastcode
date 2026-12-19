"""Audit saved records offline. No model calls, compilation or program execution by default."""
import argparse
from collections import Counter
import hashlib
import json
from math import sqrt
import re

from contract import contract
from execute import TARGETS, measure, passed
from infer import requests
from plan import ARMS, HERE, exercises, sha, variants, verify
from syntax import declarations, translate

RECORDS = HERE / "records.jsonl"
RUNS = HERE / "runs.jsonl"
REFERENCES = HERE / "references.jsonl"
RESULTS = HERE / "results.json"
SKILLS = ("read", "write", "repair")
DEFECTS = ("helper_missing", "missing_mark", "wrong_mark", "unused", "side_effect")


def load_lines(path):
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]


def identity(row):
    return tuple(row[k] for k in ("skill", "id", "arm"))


def answers(plan, records):
    tasks = {(s, key): row for s, key, _, row, _ in exercises()}
    for (key, body), rec in zip(requests(plan), records, strict=True):
        if identity(rec) != key or rec["request_sha256"] != sha(body):
            raise ValueError("wrong request or order " + repr(key))
        if not (0 < rec["completion"] <= plan["max_tokens"][key[0]] and rec["prompt"] > 0):
            raise ValueError("token count " + repr(key))
        yield rec, tasks[key[:2]]


def code(text):
    text = text.removesuffix("\n")
    fence = re.fullmatch(r"```\w*\n(.*)\n```", text, re.S)
    return fence[1] if fence else text


def repair(row, arm, line):
    """Permit horizontal space between the very same header tokens only."""
    expected, remainder = variants(row["source"])[arm].split("\n", 1)
    token = re.compile(r"[a-zA-Z_0-9]+|->|[^ \t]")
    if token.findall(expected) != token.findall(line):
        return None, False
    return line + "\n" + remainder, line == expected


def inspect_answer(rec, row):
    """Prepare a candidate or record a rejection. Never fix a bad answer."""
    skill, key, arm = identity(rec)
    report = dict(skill=skill, id=key, arm=arm, success=False)
    if rec["finish"] != "stop":
        report["rejection"] = rec["finish"]
        return report, None
    if skill == "read":
        report["success"] = rec["text"] in (row["expected"], row["expected"] + "\n")
        return report, None
    source = code(rec["text"])
    if skill == "repair":
        source, report["exact_line"] = repair(row, arm, source)
        if source is None:
            report["rejection"] = "outside allowed repair"
            return report, None
    report["contract"] = contract(row, source, arm)
    try:
        normalized = translate(source, arm)
    except ValueError as error:
        report["rejection"] = str(error)
        return report, None
    if skill == "write":
        report["program_sha256"] = sha(normalized)
        for fn in declarations(source):
            if fn.name == row["helper"]:
                report["body_sha256"] = sha(source[fn.body_start:fn.end])
    return report, normalized


def reviewed_runs(rust, digest, only=None):
    raw = RECORDS.read_bytes()
    if hashlib.sha256(raw).hexdigest() != digest:
        raise ValueError("records do not match the inspected bytes")
    records = [json.loads(line) for line in raw.splitlines()]
    for rec, row in answers(verify(), records):
        if only and rec["skill"] != only:
            continue
        _, source = inspect_answer(rec, row)
        if source is not None:
            run = measure(source, [args for args, _ in row["cases"]], rust)
            yield dict(skill=rec["skill"], id=rec["id"], arm=rec["arm"], **run)


def behavior(run, source, expected):
    if run["source_sha256"] != sha(source):
        raise ValueError("wrong executable source")
    checked = run["check"] == 0
    built = checked and all(run[t + "_build"] == 0 for t in TARGETS)
    outcomes = {}
    for t in TARGETS:
        if checked and run[t + "_build"] == 0:
            outcomes[t] = [passed(output, want) for output, (_, want)
                           in zip(run[t], expected, strict=True)]
        else:
            outcomes[t] = [False] * len(expected)
    common = sum(a and b for a, b in zip(*outcomes.values(), strict=True))
    return dict(built=built, passed_inputs=common, all_outputs=built and common == len(expected),
                target_difference=run.get("native") != run.get("wasi"))


def check_references(plan):
    distinct = [c for c in plan["cases"] if c["skill"] != "repair"]
    tasks = {(s, k): row for s, k, _, row, _ in exercises()}
    for c, run in zip(distinct, load_lines(REFERENCES), strict=True):
        key = c["skill"], c["id"]
        if key != (run["skill"], run["id"]):
            raise ValueError("wrong reference " + repr(key))
        pair = variants(tasks[key]["source"])
        for arm in ARMS:
            source = translate(pair[arm], arm)
            if not behavior(run, source, c["expected"])["all_outputs"]:
                raise ValueError("reference mismatch " + repr(key))
    return dict(programs=len(distinct), inputs=sum(len(c["expected"]) for c in distinct))


def wilson(k, n):
    z = 1.959963984540054
    p = k / n
    center = k + z*z/2
    radius = z * sqrt(n*p*(1-p) + z*z/4)
    return [round((center + sign*radius)/(n + z*z), 4) for sign in (-1, 1)]


def pairs(rows, field):
    paired = {r["id"]: {} for r in rows}
    for r in rows:
        paired[r["id"]][r["arm"]] = r.get(field, False)
    gained = [key for key, item in paired.items() if item["prefix"] and not item["suffix"]]
    lost = [key for key, item in paired.items() if item["suffix"] and not item["prefix"]]
    return dict(gains=gained, losses=lost, net=len(gained) - len(lost),
                both=sum(all(item.values()) for item in paired.values()),
                neither=sum(not any(item.values()) for item in paired.values()))


def summarize(skill, rows, cases):
    summary = {"n": len(cases), "families": dict(Counter(c["family"] for c in cases)),
               "paired": pairs(rows, "success")}
    if skill == "write":
        # A paired comparison describes independent generations. Never change
        # an answer to force identical bodies or drop pairs with different code.
        for field in ("body_sha256", "program_sha256"):
            stems = {a: {r["id"]: r.get(field) for r in rows if r["arm"] == a} for a in ARMS}
            comparable = [k for k in stems["suffix"] if all(stems[a][k] for a in ARMS)]
            different = [k for k in comparable if stems["prefix"][k] != stems["suffix"][k]]
            summary[field.removesuffix("_sha256") + "_comparison"] = dict(
                identical=len(comparable)-len(different), different=different,
                unavailable=[k for k in stems["suffix"] if k not in comparable])
    if skill != "read":
        summary["paired_builds"] = pairs(rows, "built")
    for arm in ARMS:
        side = [r for r in rows if r["arm"] == arm]
        n = len(side)
        count = sum(r["success"] for r in side)
        prompt = sum(r["prompt"] for r in side)
        completion = sum(r["completion"] for r in side)
        stats = dict(success=count, wilson95=wilson(count, n), prompt=prompt, completion=completion,
                     tokens_per_success=round((prompt+completion)/count, 2) if count else None,
                     failures=[r["id"] for r in side if not r["success"]])
        if skill != "read":
            for metric in ("built", "passed_inputs", "all_outputs", "target_difference"):
                stats[metric] = sum(r.get(metric, 0) for r in side)
            stats["inputs"] = sum(len(c["expected"]) for c in cases)
        if skill == "write":
            stats["needs_manual_classification"] = [
                r["id"] for r in side if not r.get("contract", {}).get("parsed")]
            for flag in DEFECTS:
                stats[flag] = [r["id"] for r in side if r.get("contract", {}).get(flag)]
        if skill == "repair":
            stats["exact_restorations"] = sum(r["success"] and r["exact_line"] for r in side)
        summary[arm] = stats
    return summary


def audit():
    plan = verify()
    records = load_lines(RECORDS)
    runs = iter(load_lines(RUNS))
    results = {"model": plan["model"], "references": check_references(plan),
               "frozen_at": "cfb9d4876d0680fab356f086aa115ef4a2939f61",
               "records_sha256": hashlib.sha256(RECORDS.read_bytes()).hexdigest(),
               "writing_compiler_edits": 0, "excluded_after_selection": []}
    reports = []
    for rec, row in answers(plan, records):
        report, source = inspect_answer(rec, row)
        report.update(prompt=rec["prompt"], completion=rec["completion"])
        if source is not None:
            run = next(runs)
            if identity(run) != identity(rec):
                raise ValueError("wrong run " + repr(identity(rec)))
            report.update(behavior(run, source, row["cases"]))
            report["success"] = report["all_outputs"] and report["contract"]["ok"]
        reports.append(report)
    if next(runs, None) is not None:
        raise ValueError("extra execution record")
    for skill in SKILLS:
        rows = [r for r in reports if r["skill"] == skill]
        cases = [c for c in plan["cases"] if c["skill"] == skill]
        results[skill] = summarize(skill, rows, cases)
        subset = [c for c in cases if c["u32"]]
        ids = {c["id"] for c in subset}
        results[skill]["u32"] = summarize(skill, [r for r in rows if r["id"] in ids], subset)
    results["outcomes"] = reports
    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--save", action="store_true")
    args = parser.parse_args()
    result = audit()
    if args.save:
        RESULTS.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
    if json.loads(RESULTS.read_text()) != result:
        raise ValueError("saved results do not reproduce")
    for skill in SKILLS:
        print(skill, *(result[skill][a]["success"] for a in ARMS), result[skill]["paired"])
