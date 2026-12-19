"""Recompute this run from reviewed records. Execution needs an explicit CLI path."""
import argparse
import json
import math
from pathlib import Path
import re

from collect import HERE, PLAN, fixtures, requests, sha
from dialect import checked_only, render


def is_prediction(text, expected):
    return text in (expected, expected + "\n")


def unfence(text):
    fence = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.DOTALL)
    return fence[1] if fence else text


def splice(source, case, arm, text):
    """Verify the entire reply is one expression before filling the hole."""
    expr = unfence(text).removesuffix("\n")
    lhs, rhs = case["rhs"].split("[")
    parts = [lhs, "[", rhs[:-1], "]"] if arm == "bracket" else [lhs, ".", "get", "(", rhs[:-1], ")"]
    pattern = r"[ \t]*".join(re.escape(word) for word in ["", *parts, ""])
    if not re.fullmatch(pattern, expr):
        raise ValueError("not the required expression alone")
    before, after = source.split(case["rhs"])
    result = before + expr + after
    return result, result == render(source, arm)


def inputs(case):
    return case["saved"] | case.get("supplemental", {})


def passed(run, want):
    return run["returncode"] == 0 and run["stdout"] == want + "\n"


def wilson(k, n):
    z = 1.959964
    center = k + z*z/2
    radius = z * math.sqrt(k*(n-k)/n + z*z/4)
    return [round(max(0, center + sign*radius)/(n + z*z), 4) for sign in (-1, 1)]


def comparison(rows):
    pairs = {}
    for row in rows:
        pairs.setdefault(row["id"], {})[row["arm"]] = row["success"]
    groups = {"both": [], "neither": [], "get_gains": [], "get_losses": []}
    for name, pair in pairs.items():
        if pair["get"] == pair["bracket"]:
            key = "both" if pair["get"] else "neither"
        else:
            key = "get_gains" if pair["get"] else "get_losses"
        groups[key].append(name)
    summary = {"pairs": len(pairs), **groups}
    for arm in PLAN["arms"]:
        side = [r for r in rows if r["arm"] == arm]
        count = sum(r["success"] for r in side)
        prompt = sum(r["prompt_tokens"] for r in side)
        answer = sum(r["completion_tokens"] for r in side)
        totals = {"success": count, "wilson_95": wilson(count, len(side)),
                  "prompt_tokens": prompt, "answer_tokens": answer,
                  "tokens_per_success": (prompt + answer) / count if count else None}
        for field in ("built", "exact", "after_compiler"):
            if field in side[0]:
                totals[field] = sum(r[field] for r in side)
        summary[arm] = totals
    return summary


def prepare(row, answer):
    """Construct code for inspected answers only. A rejected answer stays a failure."""
    arm, name = answer["arm"], answer["id"]
    case = PLAN["cases"][name]
    exact = None
    if answer["skill"] == "repair":
        candidate, exact = splice(row["source"], case, arm, answer["text"])
    else:
        candidate = unfence(answer["text"])
    return checked_only(candidate, arm), exact


def targets(case, evidence):
    want = inputs(case)
    for target in ("native", "wasi"):
        runs = evidence[target]["runs"]
        if not evidence[target]["build"] or len(runs) != len(want) + int("unsafe_control" in case):
            return False
        if not all(passed(run, expected) for run, expected in zip(runs, want.values())):
            return False
    return True


def execution(key, source, case, cli, log):
    args = [[arg] for arg in inputs(case)]
    if "unsafe_control" in case:
        args.append([case["unsafe_control"]])
    meta = {"key": key, "source_sha256": sha(source.encode()), "args": args}
    if cli:
        from isolate import evaluate
        data = {**meta, **evaluate(source, args, cli)}
        print(json.dumps(data, separators=(",", ":")), file=log, flush=True)
    else:
        data = json.loads(next(log))
        if any(data[k] != v for k, v in meta.items()):
            raise ValueError(f"Wrong evidence for {key}")
    return data


def overflow_control(run):
    if (run["returncode"] <= 0 or run["stdout"] != ""
            or "attempt to add with overflow" not in run["stderr"]):
        raise ValueError("Expected an overflow with no output in the unsafe control")
    return run["returncode"]


def references(rows, cli, log):
    summary = {}
    for name, row in rows.items():
        if "source" not in row:
            continue
        case = PLAN["cases"][name]
        for arm in PLAN["arms"]:
            original = row["source"]
            source = checked_only(render(original, arm), arm, case["main"].split(":")[0])
            if source != original:
                raise ValueError("Lowering changed the reference")
            key = f"reference/{name}/{arm}"
            data = execution(key, source, case, cli, log)
            if not data["check"] or data["signature"] != f"fn main({case['main']})" or not targets(case, data):
                raise ValueError(f"Failed reference check for {key}")
            if "unsafe_control" in case:
                codes = {t: overflow_control(data[t]["runs"][-1]) for t in ("native", "wasi")}
                summary[key] = {"unsafe_control_exit_codes": codes}
    return summary


def score(answer, row, cli, log):
    skill, name, arm = (answer[key] for key in ("skill", "id", "arm"))
    case = PLAN["cases"][name]
    result = {k: answer[k] for k in ("id", "arm", "prompt_tokens", "completion_tokens")}
    result["success"] = False
    if skill == "reading":
        expected, = case["saved"].values()
        result["success"] = answer["finish"] == "stop" and is_prediction(answer["text"], expected)
        return result
    result["built"] = False
    result["exact" if skill == "repair" else "after_compiler"] = False
    if answer["finish"] != "stop":
        return {**result, "rejected": "unfinished"}
    try:
        source, exact = prepare(row, answer)
    except ValueError as exc:
        return {**result, "rejected": str(exc)}
    if skill == "repair":
        result["exact"] = exact
    data = execution(f"{skill}/{name}/{arm}", source, case, cli, log)
    result["built"] = all(data[t]["build"] for t in ("native", "wasi"))
    if not data["check"]:
        if skill == "writing" and data["edits"]:
            raise ValueError("Inspect proposed compiler edits before scoring")
        return {**result, "rejected": data["diagnostic"]}
    main = case["main"].replace("<any>", r"[A-Za-z_]\w*")
    signature = re.fullmatch(r"fn main\((" + main + r")\)", data["signature"] or "")
    if not signature:
        return {**result, "rejected": "wrong signature"}
    try:
        checked_only(source, "bracket", signature[1].split(":")[0])
    except ValueError as exc:
        return {**result, "rejected": str(exc)}
    result["success"] = targets(case, data)
    if skill == "writing":
        result["after_compiler"] = result["success"]
    return result


# Limit execution to the exact batch inspected for this study.
FROZEN = "18422ed7380abf78809f2bb66e0c596a16d7642d2433aeca5028049386f32ca6"
REVIEWED = "cce33a55f715f2001709305edd398fa32ea7a7c8e3da3c22fb039715955d5bed"


def report(log, cli=None):
    raw = (HERE / "records.jsonl").read_bytes()
    if sha((HERE / "protocol.json").read_bytes()) != FROZEN:
        raise ValueError("Changed protocol")
    if sha(raw) != REVIEWED:
        raise ValueError("Not the reviewed answers")
    rows = fixtures()
    records = [json.loads(line) for line in raw.splitlines()]
    for (meta, _), answer in zip(requests(), records, strict=True):
        if any(answer[k] != v for k, v in meta.items()):
            raise ValueError("Unexpected request")
    controls = references(rows, cli, log)
    results = {
        "decision": "defer", "families": 1, "protocol": "protocol.json",
        "freeze": "6d6f15cffb73df42383f99750442d7def1859dd5",
        "snapshot": PLAN["snapshot"], "records_sha256": REVIEWED,
        "runtime": {"blasto": "0.4.0 source", "rustc": "1.88.0", "node": "24.22.3",
                    "python": "3.12.14", "llama.cpp": "b8076 d61290111",
                    "host": "Debian 13 x86-64, Intel Xeon Platinum 8573C"},
        "controls": controls,
    }
    for skill in PLAN["skills"]:
        scores = [score(a, rows[a["id"]], cli, log) for a in records if a["skill"] == skill]
        results[skill] = {**comparison(scores), "scores": scores}
    if not cli and next(log, None) is not None:
        raise ValueError("Unused evidence")
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--execute", type=Path, metavar="BLASTO", help="Recheck reviewed batch in Docker")
    parser.add_argument("--save", type=Path, help="New execution log for --execute")
    args = parser.parse_args()
    if bool(args.execute) != bool(args.save):
        parser.error("--execute and --save must be supplied together")
    path = args.save or HERE / "checks.jsonl"
    with path.open("x" if args.execute else "r", encoding="utf-8") as log:
        result = report(log, args.execute)
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
