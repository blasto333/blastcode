"""Rescore saved observations. Uses the pinned syntax probe, never executes answers."""
import argparse
from collections import Counter
import json
import math
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from execute import cases, declarations, edited, proposal, validated
from study import ARMS, digest, exercises


def read(path):
    return [json.loads(line) for line in path.read_text().splitlines()]


def index(rows):
    table = {(r["id"], r["arm"]): r for r in rows}
    if len(table) != len(rows):
        raise ValueError("duplicate observation")
    return table


def output_matches(answer, expected):
    return answer in (expected, expected + "\n")


def behavior(run, source, row):
    tests = cases(row)
    if run is None:
        if source is not None:
            raise ValueError("missing execution")
        return dict(native=False, wasi=False, built=False, inputs=0, behavior=False, disagreement=False)
    if digest(source) != run["source"]:
        raise ValueError("wrong source hash")
    built = run["native"] and run["wasi"]
    if (run["native"] or run["wasi"]) and not run["check"]:
        raise ValueError("unchecked build")
    passed = 0
    disagreement = run["native"] != run["wasi"]
    for (_, expected), (native, wasi) in zip(tests, run["outputs"], strict=True):
        passed += int(built and native == wasi == expected + "\n")
        disagreement |= native != wasi
    return dict(native=run["native"], wasi=run["wasi"], built=built, inputs=passed,
                behavior=passed == len(tests) and not run["errors"], disagreement=disagreement)


def signatures(source):
    # Compare complete declarations in these reviewed, simple single-file replies.
    return {name: re.sub(r"\s+", "", signature) for name, signature in
            re.findall(r"\bfn\s+(\w+)\s*(\([^)]*\)[^{]*)\{", declarations(source))}


def complete(src, row, execution, review):
    if not execution["behavior"]:
        return False
    needed = signatures(row["source"])
    actual = signatures(src)
    if not all(actual.get(k) == v for k, v in needed.items()):
        return False
    if row.get("helper") or row.get("loop"):
        # Manual evidence is tied to this exact answer, never inferred from a keyword.
        return review[row["id"]][digest(src)]["meets_requirement"]
    return True


def check_references(data, tasks):
    runs = index(read(data/"references.runs.jsonl"))
    total = 0
    for key, row in tasks.items():
        ref = behavior(runs.pop((key, "reference")), row["source"], row)
        if not ref["behavior"]:
            raise ValueError("reference failure: " + key)
        total += ref["inputs"]
    if runs:
        raise ValueError("unexpected reference")
    return dict(rows=len(tasks), inputs=total, distinct_sources=len({x["source"] for x in tasks.values()}))


def observations(data, stage, tasks):
    answers = read(data/(stage + ".jsonl"))
    runs = index(read(data/(stage + ".runs.jsonl")))
    corrections, review = {}, {}
    if stage == "controls":
        corrections = index(read(data/"corrections.runs.jsonl"))
        review = json.loads((data/"requirements.json").read_text())
    out = {}
    for r in validated(stage, answers):
        key, arm = pair = r["id"], r["arm"]
        row = tasks[key]
        entry = dict(prompt=r["prompt"], completion=r["completion"], unfinished=r["finish"] != "stop")
        out.setdefault(key, {})[arm] = entry
        if key.startswith("reading/"):
            entry["success"] = not entry["unfinished"] and output_matches(r["answer"], row["expected"])
            continue
        gate = proposal(r, row)
        source = gate["candidate"]
        run = runs.pop(pair) if source is not None else None
        execution = behavior(run, source, row)
        entry.update(execution)
        if key.startswith("repair/"):
            entry.update(reason=gate["reason"], collateral=gate["collateral"],
                         exact=execution["behavior"] and source == row["source"],
                         success=execution["behavior"])
            continue
        entry["success"] = complete(source, row, execution, review)
        change = bool(run and not run["check"] and run["edits"])
        if change:
            source = edited(source, run["edits"])
            execution = behavior(corrections.pop(pair), source, row)
        entry.update(corrected=change, **{"after_" + k: v for k, v in execution.items()},
                     after_success=complete(source, row, execution, review))
    if runs or corrections:
        raise ValueError("unexpected executions")
    return out


def wilson(n, total):
    z = 1.959963984540054
    mid = (n + z*z/2) / (total + z*z)
    width = z * math.sqrt(n*(1-n/total) + z*z/4) / (total + z*z)
    return [round(max(0, mid-width), 4), round(min(1, mid+width), 4)]


def pairs(rows, metric):
    wins, losses = [], []
    both = neither = 0
    for key, pair in rows.items():
        a, b = (pair[arm][metric] for arm in ARMS)
        if a == b:
            both += int(a)
            neither += int(not a)
        else:
            (wins if b else losses).append(key)
    n = len(wins) + len(losses)
    tail = sum(math.comb(n, k) for k in range(min(len(wins), len(losses)) + 1))
    result = dict(both=both, neither=neither, two_sided_sign_p=min(1, 2*tail/2**n))
    if metric == "collateral":
        return dict(result, expression_only=wins, function_only=losses)
    return dict(result, gains=wins, losses=losses)


def summarize(rows):
    n = len(rows)
    result = {"pairs": n}
    for arm in ARMS:
        values = [pair[arm] for pair in rows.values()]
        counts = {k: sum(r[k] for r in values) for k in values[0] if k != "reason"}
        total = counts["prompt"] + counts["completion"]
        counts["tokens"] = total
        for prefix in ("", "after_"):
            if prefix + "success" in counts:
                hits = counts[prefix + "success"]
                counts[prefix + "wilson95"] = wilson(hits, n)
                counts[prefix + "tokens_per_success"] = round(total/hits, 2) if hits else None
        if "reason" in values[0]:
            counts["gate"] = dict(Counter(r["reason"] for r in values))
        result[arm] = counts
    result["paired"] = {m: pairs(rows, m) for m in
                        ("success", "exact", "collateral", "built", "behavior", "after_built",
                         "after_behavior", "after_success") if m in counts}
    return result


def by_family(rows, families):
    return {f: dict(pairs=len(keys), **{arm: sum(rows[k][arm]["success"] for k in keys)
                                        for arm in ARMS})
            for f in sorted({families[k] for k in rows})
            if (keys := [k for k in rows if families[k] == f])}


def repeat_due(summary):
    a, b = (summary[arm] for arm in ARMS)
    return b["success"] > a["success"] or (
        b["success"] > 0 and b["tokens"] * a["success"] < a["tokens"] * b["success"])


def repair_result(entry):
    if entry["reason"] != "in bounds":
        return entry["reason"]
    if entry["success"]:
        return "exact" if entry["exact"] else "behavior"
    return "wrong output or failed run" if entry["built"] else "build failure"


def compute(data, primary_only):
    tasks = {k: row for k, _, _, _, row in exercises()}
    families = {k: family for k, _, family, _, _ in exercises()}
    rows = observations(data, "primary", tasks)
    primary = summarize(rows)
    due = repeat_due(primary)
    result = dict(repeat_due=due, primary_pairs=len(rows))
    if not due:
        result["decision"] = "keep whole-function replies for this setup"
    if not primary_only:
        result["references"] = check_references(data, tasks)
        if due:
            result["primary"] = primary
            repeat = observations(data, "repeat", tasks)
            result["repeat"] = summarize(repeat)
            rows.update(repeat)
        else:
            result["excluded_repeat"] = [k for k, stage, *_ in exercises() if stage == "repeat"]
        controls = observations(data, "controls", tasks)
        for skill in ("reading", "writing"):
            selected = {k: v for k, v in controls.items() if k.startswith(skill + "/")}
            result[skill] = summarize(selected)
            result[skill]["families"] = by_family(selected, families)
            for arm in ARMS:
                result[skill][arm]["first_pass_ids"] = [k for k, v in selected.items() if v[arm]["success"]]
                if skill == "writing":
                    result[skill][arm]["after_pass_ids"] = [k for k, v in selected.items() if v[arm]["after_success"]]
    result["repair"] = summarize(rows)
    result["repair"]["families"] = by_family(rows, families)
    result["repair"]["compiler_only_fixes"] = 0
    reduced = summarize({k: v for k, v in rows.items() if k != "repair/fresh:league"})
    result["repair"]["without_league"] = {arm: reduced[arm]["success"] for arm in ARMS}
    result["repair"]["by_id"] = {k: {arm: repair_result(v[arm]) for arm in ARMS}
                                    for k, v in rows.items()}
    result["protocol_sha256"] = digest((HERE/"protocol.json").read_bytes())
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data", type=Path)
    parser.add_argument("--primary-only", action="store_true")
    args = parser.parse_args()
    print(json.dumps(compute(args.data, args.primary_only), indent=2))
