"""Check all pairings and recompute scores from saved data. Never run replies."""
import argparse
from collections import Counter
import json
import math
from pathlib import Path

import study as s
from execute import BUILD, RUN, success
from freeze import encoded, verify
from review import check_reply, code, edited, file, journal, read


def require(ok, detail):
    if not ok:
        raise ValueError(detail)


def pack(work):
    """Collect a completed run. Each directory has one immutable record per cell."""
    reviews = journal(work / "reviewed.jsonl")
    changes = journal(work / "edits.jsonl")
    replies, evidence = [], []

    def load(folder, key):
        r = read(file(work / folder, key))
        require(r.pop("key") == key, key)
        return r

    for item in s.cells():
        key, skill, row, lang = item
        reply = read(file(work / "responses", key))
        check_reply(item, reply)
        replies.append(json.dumps(reply, ensure_ascii=False))
        record = dict(key=key, control=load("controls", key))
        if skill != "reading":
            record.update(first=load("answers", key), review=reviews.pop(key))
        if key in changes:
            record.update(correction=load("corrections", key), edit_review=changes.pop(key))
        evidence.append(encoded(record))
    require(not changes and not reviews, "Unexpected reviews")
    for name, lines in [("records", replies), ("evidence", evidence)]:
        (s.HERE / f"{name}.jsonl").write_text("\n".join(lines) + "\n")


def preserved(src, ref, lang):
    _, line = s.damage(ref, lang)
    candidate, target = src.split("\n"), ref.split("\n")
    return (len(candidate) == len(target) and candidate[:line] == target[:line]
            and candidate[line+1:] == target[line+1:])


def outcome(item, src, review, run, stopped):
    key, skill, row, lang = item
    require(review["key"] == key and review["source"] == s.digest(src), key)
    verdict = review["verdict"]
    require(verdict in ("ok", "reject", "unsafe") and (verdict == "ok" or review["reason"]), key)
    skipped = not stopped or verdict == "unsafe"
    require(bool(run.get("skipped")) == skipped, key)
    if not skipped:
        require(run["program"] == s.digest(s.wrap(row, lang, src)), key)
        status = run["build"]
        require(0 < len(status) <= len(BUILD[lang]) and not any(status[:-1]), key)
        require(status[-1] in (1, 2, 101) or status == [0]*len(BUILD[lang]), key)
    built = not skipped and run["build"] == [0]*len(BUILD[lang])
    n = len(s.cases(row))
    runs = run.get("runs", [])
    require(len(runs) == (n*len(RUN[lang]) if built else 0), key)
    count = sum(all(r == [0, want+"\n", ""] for r in runs[i::n])
                for i, (_, want) in enumerate(s.cases(row))) if built else 0
    behavior = success(row, lang, run)
    result = dict(built=built, behavior=behavior, correct_inputs=count, skipped=skipped,
                  disagree=lang == "blasto" and runs[:n] != runs[n:],
                  passed=behavior and verdict == "ok")
    if skill == "repair":
        ref = s.reference(skill, row, lang)
        intact = preserved(src, ref, lang)
        result.update(exact=stopped and src == ref, collateral=not intact,
                      passed=result["passed"] and intact)
    return result


def score(item, reply, evidence):
    key, skill, row, lang = item
    check_reply(item, reply)
    require(reply["prompt"] > 0 and 0 <= reply["completion"] <= s.BUDGETS[skill], key)
    ref = s.reference(skill, row, lang)
    control = evidence["control"]
    source = s.damage(ref, lang)[0] if skill == "repair" else ref
    require(control["program"] == s.digest(s.wrap(row, lang, source)), key)
    if skill == "repair":
        require(control["build"] in ([1], [2], [101]) and "runs" not in control and control.get("error"), key)
    else:
        require(success(row, lang, control), key)
    stopped = reply["finish"] == "stop"
    text = reply["text"]
    score = dict(key=key, family=row["group"], block=s.block(skill, row), prompt=reply["prompt"],
                 completion=reply["completion"], unfinished=not stopped)
    if skill == "reading":
        score["passed"] = stopped and text in (row["expected"], row["expected"]+"\n")
        return score
    first = evidence["first"]
    score.update(outcome(item, code(text), evidence["review"], first, stopped))
    if skill == "repair":
        score["raw_exact"] = stopped and text == ref
    if lang == "blasto":
        start = first if skill == "writing" else control
        if not start.get("skipped") and start["build"][-1]:
            require("edits" in start and "diagnostic" in start, key)
        require(bool(start.get("edits")) == ("correction" in evidence), key)
        if start.get("edits"):
            src = edited(item, start, reply)
            score["compiler"] = outcome(item, src, evidence["edit_review"], evidence["correction"], True)
    return score


def wilson(passed, n):
    z = 1.95996398454
    center = (passed + z*z/2) / (n + z*z)
    half = z * math.sqrt(passed*(1-passed/n) + z*z/4) / (n + z*z)
    return [round(max(0, center-half), 4), round(min(1, center+half), 4)]


def paired(base, peer):
    require(base.keys() == peer.keys(), "Pair mismatch")
    gains = [k for k in base if base[k] and not peer[k]]
    losses = [k for k in base if peer[k] and not base[k]]
    n = len(gains) + len(losses)
    low = min(len(gains), len(losses))
    p = min(1., 2 * sum(math.comb(n, i) for i in range(low+1)) / 2**n)
    both = sum(base.values()) - len(gains)
    return dict(both=both, neither=len(base)-both-n, blasto_only=gains,
                peer_only=losses, two_sided_sign_p=round(p, 8))


def summarize(skill, scores):
    groups, stats = {}, {}
    for lang in s.LANGS:
        group = {v["key"].split("/")[1]: v for v in scores if v["key"].endswith("/"+lang)}
        groups[lang] = {k: v["passed"] for k, v in group.items()}
        n = len(group)
        passed = sum(groups[lang].values())
        totals = Counter()
        for v in group.values():
            totals.update({k: x for k, x in v.items() if isinstance(x, int) and k != "block"})
        cost = totals["prompt"] + totals["completion"]
        stats[lang] = dict(n=n, **totals, wilson95=wilson(passed, n),
                           tokens_per_success=round(cost/passed, 2) if passed else None)
    pairs = {l: paired(groups["blasto"], groups[l]) for l in s.LANGS if l != "blasto"}
    result = dict(counts=stats, pairs=pairs)
    if skill != "reading":
        base = {v["key"].split("/")[1]: v for v in scores if v["key"].endswith("/blasto")}
        after = {k: v.get("compiler", v if skill == "writing" else {}) for k, v in base.items()}
        before = groups["blasto"] if skill == "writing" else dict.fromkeys(base, False)
        assisted = {k: v.get("passed", False) for k, v in after.items()}
        result["blasto_one_compiler_pass"] = dict(
            edited=[k for k, v in base.items() if "compiler" in v],
            built=sum(v.get("built", False) for v in after.values()),
            passed=sum(assisted.values()), gained=[k for k in base if assisted[k] and not before[k]],
            lost=[k for k in base if before[k] and not assisted[k]])
    return result


def decision(overall, blocks):
    if (overall["reading"]["counts"]["blasto"]["passed"] < 26 or
            overall["writing"]["blasto_one_compiler_pass"]["passed"] < 26):
        return "keep"
    deltas = []
    for skill in s.BUDGETS:
        for peer in list(s.LANGS)[1:]:
            pairs = [block[skill]["pairs"][peer] for block in blocks]
            deltas.append([len(p["blasto_only"]) - len(p["peer_only"]) for p in pairs])
    if all(min(d) >= 0 for d in deltas) and any(min(d) > 0 for d in deltas):
        return "advance for independent confirmation"
    return "keep"


def report():
    verify()
    replies = journal(s.HERE / "records.jsonl")
    evidence = journal(s.HERE / "evidence.jsonl")
    sizes = read(s.HERE / "tokens.json")
    keys = [k for k, *_ in s.cells()]
    require(keys == list(replies) == list(evidence), "Incomplete, extra or misordered cells")
    require(set(sizes) == {k for k in keys if not k.startswith("repair/")}, "Reference sizes")
    rows = [score(item, replies[item[0]], evidence[item[0]]) for item in s.cells()]
    overall, families, costs = {}, {}, {}
    blocks = [{}, {}]
    for skill in s.BUDGETS:
        subset = [r for r in rows if r["key"].startswith(skill+"/")]
        overall[skill] = summarize(skill, subset)
        for i, block in enumerate(blocks):
            block[skill] = summarize(skill, [r for r in subset if r["block"] == i+1])
        families[skill] = {
            name: {l: sum(r["passed"] for r in subset if r["family"] == name and r["key"].endswith("/"+l))
                   for l in s.LANGS} for name in sorted({r["family"] for r in subset})}
        if skill != "repair":
            costs[skill] = {}
            for lang in s.LANGS:
                logic, whole = map(sum, zip(*(v for k, v in sizes.items()
                                              if k.startswith(skill+"/") and k.endswith("/"+lang))))
                costs[skill][lang] = dict(functions=logic, program=whole, adapter=whole-logic)
    return dict(recommendation=decision(overall, blocks), exclusions=[], exercises=64,
                overall=overall, by_block=blocks, family_passes=families, reference_tokens=costs,
                cells=rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pack", type=Path, help="Collect a new complete run")
    args = parser.parse_args()
    if args.pack:
        pack(args.pack)
    result = report()
    path = s.HERE / "results.json"
    if args.pack:
        # Keep paired tables legible and one answer per line in diffs.
        tables = json.dumps({k: v for k, v in result.items() if k != "cells"}, indent=2)
        cells = ",\n".join("    " + encoded(v) for v in result["cells"])
        path.write_text(tables[:-2] + ',\n  "cells": [\n' + cells + '\n  ]\n}\n')
    require(result == read(path), "Saved summary differs")
    print("Verified 384 scores, references, damaged controls and paired summaries")
