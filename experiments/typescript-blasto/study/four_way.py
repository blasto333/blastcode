"""Read four paired results. Does not invoke compilers, programs or models."""
import argparse
import csv
from itertools import combinations
import json
import math
from pathlib import Path
import sys

import collect
import score
import summary
import typescript_control as control
from compare import REAL

ARMS = ("current", "familiar", "typescript", "expanded")
STATIC = ("checked", "types", "names", "contract")
EXECUTED = ("compiled", "behavior", "correct")


def fields(skill, arm):
    if skill == "read":
        return ("correct",)
    return STATIC if arm == "typescript" else STATIC + EXECUTED


def lines(path):
    return [json.loads(line) for line in path.read_bytes().splitlines()]


def load(replayed, typescript):
    origin = lines(collect.HERE / "records.jsonl")
    # Verify the saved prompts, coverage and scores before using their replies.
    summary.summarize(origin, collect.verify(collect.HERE / "manifest.json"))
    index = {(r["model"], r["arm"], r["id"]): r for r in origin}
    for result in replayed:
        arm = result["arm"]
        if arm not in ("current", "familiar", "expanded") or (
                (score.FIELDS - {"model", "arm", "id"}) & result.keys()):
            raise ValueError("Unexpected replay fields")
        base = index[result["model"], "familiar" if arm == "expanded" else arm, result["id"]]
        if arm != "expanded":
            evidence = ("review_sha256", "error", "native_cases", "wasi_cases")
            for key in summary.metrics(base["skill"]) + evidence:
                if base.get(key) != result.get(key):
                    raise ValueError(f"Changed baseline {base['id']} {key}")
        yield {**{k: base[k] for k in score.FIELDS}, **result}
    stamp = control.verify()
    for row in typescript:
        task = REAL[row["id"]]
        if (row["arm"] != "typescript" or row["manifest_sha256"] != stamp
                or row["prompt_sha256"] != collect.digest(control.request(row["model"], task))):
            raise ValueError("TypeScript prompt mismatch")
        if row["skill"] != "read" and set(EXECUTED) & row.keys():
            raise ValueError("Cannot claim execution of TypeScript")
        yield row


def group(rows):
    groups = {(m, s, a): {} for m in collect.MODELS for s in collect.LIMITS for a in ARMS}
    for row in rows:
        model, skill, arm, key = (row[k] for k in ("model", "skill", "arm", "id"))
        batch = groups[model, skill, arm]
        if key in batch or REAL[key]["skill"] != skill:
            raise ValueError(f"Unexpected task {key}")
        batch[key] = row
        if (any(type(row[k]) is not bool for k in fields(skill, arm))
                or any(type(row[k]) is not int or row[k] < 0 for k in ("prompt_tokens", "completion_tokens"))
                or row["completion_tokens"] > collect.LIMITS[skill]
                or row["prompt_tokens"] + collect.LIMITS[skill] > collect.CONTEXT
                or not math.isfinite(row["batch_seconds"])
                or not 0 <= row["seconds"] <= row["batch_seconds"]):
            raise ValueError(f"Invalid measures for {key}")
        if row["finish_reason"] != "stop" and any(row[k] for k in fields(skill, arm)):
            raise ValueError(f"Truncation credited for {key}")
        if skill == "read":
            output = REAL[key]["cases"][0][1]
            exact = row["reply"] in (output, output.removesuffix("\n"))
            if row["correct"] != (exact and row["finish_reason"] == "stop"):
                raise ValueError(f"Incorrect prediction score for {key}")
        else:
            if row["contract"] != (row["checked"] and row["names"] and row["types"]):
                raise ValueError(f"Inconsistent main signature for {key}")
            if (row["names"] or row["types"]) and not row["checked" if arm == "typescript" else "compiled"]:
                raise ValueError(f"Unverified signature for {key}")
            if arm != "typescript":
                if row["compiled"]:
                    runs = [row["native_cases"], row["wasi_cases"]]
                    if (any(len(run) != len(REAL[key]["cases"]) or
                            not all(type(v) is bool for v in run) for run in runs)
                            or row["behavior"] != all(map(all, runs))):
                        raise ValueError(f"Inconsistent test results for {key}")
                if (row["correct"] != (row["behavior"] and row["contract"])
                        or (row["behavior"] and not row["compiled"])
                        or (row["compiled"] and not row["checked"])):
                    raise ValueError(f"Inconsistent build score for {key}")
    for (model, skill, arm), batch in groups.items():
        if batch.keys() != {k for k, t in REAL.items() if t["skill"] == skill}:
            raise ValueError(f"Incomplete batch {model} {skill} {arm}")
        if len({r["batch_seconds"] for r in batch.values()}) != 1:
            raise ValueError("Unexpected batch times")
    return groups


def totals(groups):
    for (model, skill, arm), batch in groups.items():
        rows = batch.values()
        counts = {k: sum(r[k] for r in rows) for k in fields(skill, arm)}
        yield dict(model=model, skill=skill, arm=arm, tasks=len(rows), **counts,
                   unfinished=sum(r["finish_reason"] != "stop" for r in rows),
                   batch_seconds=next(iter(rows))["batch_seconds"],
                   mean_seconds=round(sum(r["seconds"] for r in rows) / len(rows), 6),
                   prompt_tokens=sum(r["prompt_tokens"] for r in rows),
                   completion_tokens=sum(r["completion_tokens"] for r in rows))


def pairs(groups):
    for model in collect.MODELS:
        for skill in collect.LIMITS:
            for left, right in combinations(ARMS, 2):
                a, b = (groups[model, skill, arm] for arm in (left, right))
                for key in fields(skill, left):
                    if key not in fields(skill, right):
                        continue
                    yield dict(model=model, skill=skill, before=left, after=right, metric=key,
                               gained=[i for i in a if not a[i][key] and b[i][key]],
                               lost=[i for i in a if a[i][key] and not b[i][key]])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pairs", action="store_true")
    parser.add_argument("--replay", type=Path, default=collect.HERE / "replay.jsonl")
    parser.add_argument("--typescript", type=Path, default=collect.HERE / "typescript.jsonl")
    args = parser.parse_args()
    groups = group(load(lines(args.replay), lines(args.typescript)))
    if args.pairs:
        print(json.dumps(list(pairs(groups)), indent=2))
    else:
        header = ["model", "skill", "arm", "tasks", *STATIC, *EXECUTED, "unfinished", *summary.COSTS]
        writer = csv.DictWriter(sys.stdout, header, lineterminator="\n")
        writer.writeheader()
        writer.writerows(totals(groups))


if __name__ == "__main__":
    main()
