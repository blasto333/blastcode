"""Recompute paired counts offline. This script never builds programs or contacts a model."""

import argparse
from collections import Counter
import json
from math import comb, sqrt
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from measure import apply_edits, repair, validate, writing_source
from study import ARMS, HERE, PLAN, cases, digest, encode, variant, verify


def wilson(k, n):
    p, z = k / n, 1.959963984540054
    center = p + z*z / (2*n)
    half = z * sqrt(p*(1-p)/n + z*z/(4*n*n))
    return [round(max(0, min(1, x / (1 + z*z/n))), 4) for x in (center-half, center+half)]


def paired(items, metric):
    gains, losses = [], []
    scores = {}
    for key, pair in items.items():
        left, right = (pair[arm][metric] for arm in ARMS)
        if left != right:
            (gains if right else losses).append(key)
    n = len(items)
    for arm in ARMS:
        won = [k for k, p in items.items() if p[arm][metric]]
        prompt, completion = (sum(p[arm][t] for p in items.values()) for t in ("prompt", "completion"))
        scores[arm] = dict(success=len(won), wilson95=wilson(len(won), n),
                           prompt=prompt, completion=completion,
                           tokens_per_success=round((prompt+completion)/len(won), 2) if won else None)
    d = len(gains) + len(losses)
    tail = sum(comb(d, i) for i in range(min(len(gains), len(losses))+1))
    both = scores["arrow"]["success"] - len(losses)
    return dict(n=n, **scores, gains=gains, losses=losses, both=both, neither=n-both-d,
                net=len(gains)-len(losses), sign_p=round(min(1.0, 2*tail/2**d), 6))


def strata(items, metric, field):
    result = {}
    for key, pair in items.items():
        group = PLAN["pairs"][key][field]
        counts = result.setdefault(group, Counter(n=0, arrow=0, colon=0))
        counts["n"] += 1
        for arm in ARMS:
            counts[arm] += int(pair[arm][metric])
    return result


def lines(path):
    return [json.loads(line) for line in path.read_bytes().splitlines()]


def outcomes(row, arm, code, evidence):
    if digest(code) != evidence["sha256"]:
        raise ValueError("Execution for wrong source")
    if "error" in evidence:
        return dict(build=False, passed=0, complete=False, reason=evidence["error"])
    native, wasi = evidence["native"], evidence["wasi"]
    built = native["build"] and wasi["build"]
    if not built:
        return dict(build=False, passed=0, complete=False, reason="build")
    failures = set(native["failed"]) | set(wasi["failed"])
    if failures - {str(i) for i in range(len(cases(row)))}:
        raise ValueError("Unknown input")
    for target in (native, wasi):
        runs = []
        for i, (_, output) in enumerate(cases(row)):
            expected = dict(status=0, stdout=output+"\n", stderr=target.get("stderr", {}).get(str(i), ""))
            run = target["failed"].get(str(i), expected)
            if str(i) in target["failed"] and not run["status"] and run["stdout"] == expected["stdout"]:
                raise ValueError("Passing input marked failed")
            runs.append(run)
        if digest(encode(runs)) != target["outputs_sha256"]:
            raise ValueError("Output record mismatch")
    reasons = []
    if "helper" in row:
        required = re.findall(r"^(fn [^\n{]+) \{", variant(row["source"], arm), re.M)
        if sorted(required) != evidence["signatures"]:
            reasons.append("signature")
        if not evidence["called"]:
            reasons.append("unused")
    if native["tests"] is False or wasi["tests"] is False:
        reasons.append("inline tests")
    if failures:
        reasons.append("output")
    return dict(build=True, passed=len(cases(row))-len(failures), complete=not reasons,
                reason=", ".join(reasons) or "pass",
                disagreement=native["outputs_sha256"] != wasi["outputs_sha256"])


def analyze(skill, tasks, directory):
    replies = lines(directory / (skill + ".jsonl"))
    validate(replies, skill)
    evidence = {}
    if skill != "reading":
        for item in lines(directory / (skill + "-runs.jsonl")):
            index = (item["key"], item["arm"])
            if index in evidence:
                raise ValueError(index)
            evidence[index] = item
    corrections = {}
    if skill == "writing" and any(item["first"].get("edits") for item in evidence.values()):
        for edit in lines(directory / "corrections.jsonl"):
            index = (edit["key"], edit["arm"])
            if index in corrections:
                raise ValueError(index)
            corrections[index] = edit["corrected"]
    items = {}
    for item in replies:
        key, arm, text = item["key"], item["arm"], item["text"]
        row, _ = tasks[key]
        info = {k: item[k] for k in ("prompt", "completion")}
        items.setdefault(key, {})[arm] = info
        if skill == "reading":
            info["complete"] = item["finish"] == "stop" and text in (row["expected"], row["expected"]+"\n")
            continue
        code = None
        if item["finish"] != "stop":
            status = "unfinished"
        elif skill == "repair":
            status, code = repair(row, arm, text)
        else:
            code = writing_source(text)
        if code is None:
            info.update(build=False, passed=0, complete=False, reason=status)
        else:
            run = evidence.pop((key, arm))
            info.update(outcomes(row, arm, code, run["first"]))
        if skill == "repair":
            info.update(change=status, exact=info["complete"] and status == "exact")
        else:
            corrected = info
            if code is not None and run["first"].get("edits"):
                copy = apply_edits(code, run["first"]["edits"])
                corrected = outcomes(row, arm, copy, corrections.pop((key, arm)))
                info["edited"] = True
                info["disagreement"] = corrected.get("disagreement", False)
            info.update(corrected=corrected["complete"], corrected_build=corrected["build"],
                        corrected_cases=corrected["passed"])
    if evidence or corrections:
        raise ValueError("Unexpected execution")
    summary = paired(items, "complete")
    summary["by_first_result"] = strata(items, "complete", "result")
    summary["by_family"] = strata(items, "complete", "family")
    if skill != "reading":
        summary["build"] = paired(items, "build")
        summary["cases"] = {arm: sum(p[arm]["passed"] for p in items.values()) for arm in ARMS}
        summary["target_differences"] = [k+"/"+a for k, p in items.items() for a in ARMS
                                        if p[a].get("disagreement")]
        category = "change" if skill == "repair" else "reason"
        summary[category] = {arm: Counter(p[arm][category] for p in items.values()) for arm in ARMS}
    if skill == "writing":
        summary["edited"] = [k+"/"+a for k, p in items.items() for a in ARMS if p[a].get("edited")]
        summary["after_one_pass"] = paired(items, "corrected")
        summary["after_one_pass"]["cases"] = {
            a: sum(p[a]["corrected_cases"] for p in items.values()) for a in ARMS
        }
        summary["after_one_pass"]["by_first_result"] = strata(items, "corrected", "result")
        summary["build_after_one_pass"] = paired(items, "corrected_build")
    elif skill == "repair":
        summary["exact"] = paired(items, "exact")
    return summary


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reading-only", action="store_true")
    args = parser.parse_args()
    tasks = verify()
    skills = ["reading"] if args.reading_only else PLAN["order"]
    results = {skill: analyze(skill, tasks, HERE) for skill in skills}
    print(json.dumps(results, indent=2, sort_keys=True))
