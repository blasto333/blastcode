"""Aggregate a manual trial. Keep prompts, replies and task identifiers out of summaries."""
from collections import defaultdict
import math
from statistics import median


ARMS = {"read": ("public", "compact", "examples"), "write": ("public", "compact", "header")}
CASES = 5


def _timing(rows):
    times = sorted(r["elapsed_ms"] for r in rows)
    elapsed = sum(times)
    prompt = sum(r["prompt_tokens"] for r in rows)
    completion = sum(r["completion_tokens"] for r in rows)
    return dict(requests=len(rows), unfinished=sum(r["finish"] != "stop" for r in rows),
                blocked=sum(r["finish"] == "blocked" for r in rows),
                prompt_tokens=prompt, completion_tokens=completion, total_tokens=prompt + completion,
                elapsed_ms=elapsed, median_ms=median(times), p95_ms=times[math.ceil(.95 * len(rows)) - 1],
                tokens_per_second=round(1000 * completion / elapsed, 2) if elapsed else None)


def _identity(row):
    return row["model"], row["id"], row["repeat"]


def _checks(result):
    return result["passed"] == CASES and all(result[k] for k in ("compiled", "params", "names", "tests"))


def _writing(results):
    return dict(built=sum(r["compiled"] for r in results),
                types=sum(r["params"] for r in results), names=sum(r["names"] for r in results),
                passed_cases=sum(r["passed"] for r in results), total_cases=CASES * len(results),
                behavior=sum(r["passed"] == CASES for r in results),
                checks=sum(_checks(r) for r in results))


def _compare(stats, current, public):
    paired = current.keys() & public.keys()
    if paired:
        stats["vs_public"] = dict(paired=len(paired),
                                  gained=sum(current[k] and not public[k] for k in paired),
                                  lost=sum(public[k] and not current[k] for k in paired))


def summarize(rows, runs=None):
    if not rows:
        raise ValueError("Expected at least one request")
    groups = defaultdict(dict)
    for row in rows:
        skill, arm = row["skill"], row["arm"]
        if (arm not in ARMS.get(skill, ()) or row["finish"] not in ("stop", "length", "blocked")
                or type(row["repeat"]) is not int or row["repeat"] < 1
                or any(type(row[k]) is not int or row[k] < 0 for k in ("prompt_tokens", "completion_tokens"))
                or not math.isfinite(row["elapsed_ms"]) or row["elapsed_ms"] < 0
                or (skill == "read" and type(row["correct"]) is not bool)):
            raise ValueError("Invalid request metrics")
        group = groups[skill, arm]
        key = _identity(row)
        if key in group:
            raise ValueError("Duplicate request")
        group[key] = row

    if runs is not None:
        scores = {(r["arm"], _identity(r)): r for r in runs}
        expected = {(arm, k) for (s, arm), group in groups.items() if s == "write" for k in group}
        if len(scores) != len(runs) or scores.keys() != expected:
            raise ValueError("Expected one score per writing request")

    summary = dict(total=_timing(rows), read={}, write={})
    # Public goes first so each comparison uses the same stage, model, task and repeat.
    for skill, arms in ARMS.items():
        baseline = {}
        for arm in arms:
            group = groups.get((skill, arm))
            if not group:
                continue
            stats = summary[skill][arm] = _timing(group.values())
            if skill == "read":
                hits = {k: r["finish"] == "stop" and r["correct"] for k, r in group.items()}
                stats["exact"] = sum(hits.values())
                if arm == "public":
                    baseline = hits
                else:
                    _compare(stats, hits, baseline)
            elif runs is None:
                stats["pending"] = True
            else:
                attempts = {k: scores[arm, k] for k in group}
                stats["edits"] = sum(r["after"] is not None for r in attempts.values())
                stats["fixed"] = sum(r["after"] is not None and not _checks(r["first"])
                                     and _checks(r["after"]) for r in attempts.values())
                for stage in ("first", "after"):
                    results = {k: r[stage] or r["first"] for k, r in attempts.items()}
                    stats[stage] = _writing(results.values())
                    hits = {k: _checks(r) for k, r in results.items()}
                    if arm == "public":
                        baseline[stage] = hits
                    else:
                        _compare(stats[stage], hits, baseline.get(stage, {}))
    return summary


def _changes(stats):
    pair = stats.get("vs_public")
    return "+{gained} / −{lost} of {paired}".format(**pair) if pair else "—"


def markdown(summary):
    lines = ["## Compact benchmark", ""]
    if any(arm != "public" for skill in ARMS for arm in summary[skill]):
        lines += ["Comparisons show gains and losses against the public guide on matching "
                  "model, task and repeat pairs. A dash means no comparison is available.", ""]
    if summary["read"]:
        lines += ["### Reading", "", "| Guide | Exact outputs | vs public |", "|---|---:|---:|"]
        for arm, r in summary["read"].items():
            lines.append(f"| {arm} | {r['exact']}/{r['requests']} | {_changes(r)} |")
        lines.append("")
    if summary["write"]:
        lines += ["### Writing", ""]
        if any(r.get("pending") for r in summary["write"].values()):
            lines += ["Writing scores are pending review and execution.", ""]
        else:
            lines += ["| Guide | Stage | Built | Types | Names | Cases | Behavior | Checks | vs public |",
                      "|---|---|---:|---:|---:|---:|---:|---:|---:|"]
            for arm, r in summary["write"].items():
                for stage in ("first", "after"):
                    s = r[stage]
                    lines.append(f"| {arm} | {stage} | {s['built']} | {s['types']} | {s['names']} | "
                                 f"{s['passed_cases']}/{s['total_cases']} | {s['behavior']} | "
                                 f"{s['checks']}/{r['requests']} | {_changes(s)} |")
            lines += ["", "Behavior requires all five cases on both targets. Checks also require "
                      "the requested types, names and passing inline tests. After includes unchanged replies.", ""]
            lines += ["| Guide | Edited copies scored | Newly passing |", "|---|---:|---:|"]
            for arm, r in summary["write"].items():
                lines.append(f"| {arm} | {r['edits']} | {r['fixed']} |")
            lines.append("")
    lines += ["### Requests", "", "| Group | Count | Unfinished | Blocked | Input | Output | Total tokens "
              "| Median ms | p95 ms | Seconds | Output tokens/s |",
              "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"]
    groups = [(f"{skill} {arm}", r) for skill in ARMS for arm, r in summary[skill].items()]
    for name, r in groups + [("Total", summary["total"])]:
        rate = r["tokens_per_second"]
        lines.append(f"| {name} | {r['requests']} | {r['unfinished']} | {r['blocked']} | "
                     f"{r['prompt_tokens']} | {r['completion_tokens']} | {r['total_tokens']} | "
                     f"{r['median_ms']:g} | {r['p95_ms']:g} | {r['elapsed_ms']/1000:.3f} | "
                     f"{rate if rate is not None else '—'} |")
    lines += ["", "Unfinished includes blocked replies. Time includes prompt processing and excludes "
              "server startup. Rates use total output tokens divided by total request time.", ""]
    return "\n".join(lines)
