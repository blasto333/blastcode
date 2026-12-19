"""Recompute paired counts without a compiler or a model."""
import argparse
from collections import Counter
import json
from math import comb, sqrt
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from measure import checked
from score import score
from study import ARMS, LIMIT, PLAN, damage, digest, pairs, verify


def wilson(k, n):
    z = 1.959963984540054
    center = k + z*z / 2
    half = z * sqrt(k * (1 - k/n) + z*z/4)
    return [round((center + sign * half) / (n + z*z), 4) for sign in (-1, 1)]


def exact_p(wins, losses):
    n = wins + losses
    return min(1.0, 2 * sum(comb(n, i) for i in range(min(wins, losses) + 1)) / 2**n)


def compare(paired, field):
    both = neither = 0
    gains, losses = [], []
    for name, (bare, paren) in paired.items():
        if bare[field] and paren[field]:
            both += 1
        elif paren[field]:
            gains.append(name)
        elif bare[field]:
            losses.append(name)
        else:
            neither += 1
    return dict(both=both, neither=neither, gains=gains, losses=losses,
                exact_two_sided_p=exact_p(len(gains), len(losses)))


def summary(stage, skill, rows, corrected=False):
    tasks = {name: task for kind, name, task in pairs(stage) if kind == skill}
    family = {row["path"].removesuffix(".json") + "/" + row["id"]: row["family"]
              for row in json.loads(PLAN.read_bytes())[stage]["exercises"]}
    results = {}
    for row in rows:
        _, name, arm = row["key"]
        task, result = tasks[name], row["result"]
        if skill == "read" and result != score(task, skill, arm, row):
            raise ValueError("incorrect prediction score")
        if skill == "repair":
            exact = row["finish"] == "stop" and row["text"].strip() == damage(task, arm)[1]
            if exact != result["exact"]:
                raise ValueError("incorrect restoration score")
        if corrected:
            if "edits" in result and "corrected" not in result:
                raise ValueError("pending compiler edits")
            result = result.get("corrected", result)
        if result["success"]:
            if row["finish"] != "stop" or "error" in result:
                raise ValueError("failed reply counted")
            if skill != "read" and (not result["compiled"] or result["target_mismatch"]
                                    or result["passed"] != len(task["cases"])):
                raise ValueError("incomplete program counted")
        results[name, arm] = result

    paired = {name: [results[name, arm] for arm in ARMS] for name in tasks}
    report = {"n": len(tasks), "paired": compare(paired, "success")}
    if skill != "read":
        report["builds_paired"] = compare(paired, "compiled")
    if skill == "repair":
        report["exact_paired"] = compare(paired, "exact")
    for arm in ARMS:
        answers = [r for r in rows if r["key"][2] == arm]
        outcomes = [results[name, arm] for name in tasks]
        k = sum(r["success"] for r in outcomes)
        prompt = sum(r["prompt_tokens"] for r in answers)
        answer = sum(r["completion_tokens"] for r in answers)
        totals = dict(success=k, wilson95=wilson(k, len(tasks)), prompt_tokens=prompt,
                      completion_tokens=answer, tokens_per_success=round((prompt + answer)/k, 2) if k else None,
                      unfinished=sum(r["finish"] != "stop" for r in answers))
        if skill != "read":
            totals.update(compiled=sum(r["compiled"] for r in outcomes),
                          passed_inputs=sum(r["passed"] for r in outcomes),
                          inputs=sum(len(t["cases"]) for t in tasks.values()),
                          target_mismatches=sum(r.get("target_mismatch", False) for r in outcomes),
                          failures=dict(Counter(r["error"] for r in outcomes if "error" in r)))
        if skill == "repair":
            totals["exact"] = sum(r["exact"] for r in outcomes)
        if corrected:
            totals["suggestion_batches"] = sum("edits" in r["result"] for r in answers)
        report[arm] = totals
    report["families"] = {}
    for group in sorted({family[name] for name in tasks}):
        subset = {name: item for name, item in paired.items() if family[name] == group}
        report["families"][group] = dict(n=len(subset), **{
            arm: sum(results[name, arm]["success"] for name in subset) for arm in ARMS})
    return report


def aggregate(stage, directory, skills):
    verify()
    report = {"stage": stage, "protocol_sha256": digest(PLAN)}
    for skill in skills:
        text = (directory / (skill + ".jsonl")).read_text(encoding="utf-8")
        rows = checked(stage, skill, text)
        report[skill] = summary(stage, skill, rows)
        report[skill]["records_sha256"] = digest(text)
        if skill == "write":
            report["after_compiler"] = summary(stage, skill, rows, corrected=True)
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", choices=["primary", "repeat"])
    parser.add_argument("directory", type=Path)
    parser.add_argument("--reading-only", action="store_true", help="First milestone")
    args = parser.parse_args()
    print(json.dumps(aggregate(args.stage, args.directory, ["read"] if args.reading_only else LIMIT),
                     indent=2))
