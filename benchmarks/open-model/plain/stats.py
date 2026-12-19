"""Summarize validated observations. Pair arms by model and task, never by file order."""
from collections import Counter, defaultdict
from math import ceil
from statistics import median

import trial


BASELINES = {"public": (), "cards": ("public",), "plain": ("public", "cards"),
             "typed": ("plain",), "adapter": ("plain",)}


def _usage(rows):
    times = sorted(r["elapsed_ms"] for r in rows)
    elapsed = round(sum(times), 2)
    prompt = sum(r["prompt_tokens"] for r in rows)
    completion = sum(r["completion_tokens"] for r in rows)
    return dict(requests=len(rows), unfinished=sum(r["finish"] != "stop" for r in rows),
                prompt_tokens=prompt, completion_tokens=completion, total_tokens=prompt + completion,
                elapsed_ms=elapsed, median_ms=round(median(times), 3), p95_ms=times[ceil(.95 * len(times)) - 1],
                tokens_per_second=round(1000 * completion / elapsed, 2) if elapsed else None)


def _complete(result):
    return result["passed"] == 5 and all(result[k] for k in ("compiled", "params", "names", "tests"))


def _writing(results):
    correct = sum(_complete(r) for r in results)
    return dict(compiled=sum(r["compiled"] for r in results),
                types=sum(r["params"] for r in results), names=sum(r["names"] for r in results),
                failed_inline=sum(r["compiled"] and not r["tests"] for r in results),
                passed_cases=sum(r["passed"] for r in results), total_cases=5 * len(results),
                behavior=sum(r["passed"] == 5 for r in results),
                disagreements=sum(r["disagreement"] for r in results),
                errors=dict(Counter(r["error"] for r in results if r["error"])),
                correct=correct, failed=len(results) - correct)


def _paired(current, baseline):
    keys = current.keys() & baseline.keys()
    return dict(paired=len(keys), baseline=sum(baseline[k] for k in keys),
                correct=sum(current[k] for k in keys),
                gained=sum(current[k] and not baseline[k] for k in keys),
                lost=sum(baseline[k] and not current[k] for k in keys))


def _arms(skill, rows, runs):
    groups = defaultdict(dict)
    for row in rows:
        groups[row["arm"]][row["model"], row["id"]] = row
    totals, hits = {}, defaultdict(dict)
    for arm, group in sorted(groups.items()):
        stats = totals[arm] = _usage(group.values())
        if skill == "read":
            exact = {k: r["finish"] == "stop" and r["correct"] for k, r in group.items()}
            hits["read"][arm] = exact
            stats.update(correct=sum(exact.values()), failed=len(group) - sum(exact.values()))
            continue

        attempts = {k: runs[k[0], arm, k[1]] for k in group}
        stats["hash_literal"] = sum('" #"' in r["text"] for r in group.values())
        for stage in (("first",) if arm == "typed" else ("first", "after")):
            # Keep unchanged answers in the denominator after the compiler pass.
            results = {k: r[stage] or r["first"] for k, r in attempts.items()}
            stats[stage] = _writing(results.values())
            hits[stage][arm] = {k: _complete(r) for k, r in results.items()}
        if arm != "typed":
            changes = _paired(hits["after"][arm], hits["first"][arm])
            stats.update(edits=sum(r["after"] is not None for r in attempts.values()),
                         fixed=changes["gained"], regressed=changes["lost"])

    for stage, scores in hits.items():
        for arm, current in scores.items():
            target = totals[arm] if stage == "read" else totals[arm][stage]
            for other in BASELINES[arm]:
                if other in scores:
                    pair = _paired(current, scores[other])
                    if pair["paired"]:
                        target["vs_" + other] = pair
    return totals


def _report(rows, runs, numbers):
    report = _usage(rows)
    for skill in ("read", "write"):
        subset = [r for r in rows if r["skill"] == skill]
        arms = report[skill] = _arms(skill, subset, runs)
        # Show the base guide's costs and absolute scores on the syntax panel too.
        typed = {(r["model"], r["id"]) for r in subset if r["arm"] == "typed"}
        matched = [r for r in subset if r["arm"] == "plain" and (r["model"], r["id"]) in typed]
        if matched:
            arms["plain"]["non_loop"] = _arms(skill, matched, runs)["plain"]
        if skill == "write":
            two_lines = [r for r in subset if r["id"] in numbers]
            for arm, results in _arms(skill, two_lines, runs).items():
                arms[arm]["numbers"] = results
    return report


def summarize(records, runs):
    numbers = {t["id"] for t in trial.tasks("write") if t["category"] == "numbers"}
    index = {(r["model"], r["arm"], r["id"]): r for r in runs}
    models = defaultdict(list)
    for row in records:
        models[row["model"]].append(row)
    return dict(total=_report(records, index, numbers),
                models={m: _report(rows, index, numbers) for m, rows in sorted(models.items())})
