"""Recompute paired results from saved evidence. No compiler, containers or model."""
import argparse
from collections import Counter
import json
from math import comb, sqrt
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from experiment import ARMS, HERE, PRIMARY, REPEAT, SKILLS, digest, encode, frozen, select, verify_pair
from measure import batch, candidate, validate

TARGETS = ("native", "wasi")


def reading(answer, expected):
    return answer["finish"] == "stop" and answer["text"] in (expected, expected + "\n")


def outputs(row, code, execution):
    cases = row["cases"]
    if execution["input_sha256"] != digest(encode([code, [a for a, _ in cases]])):
        raise ValueError(f"measurement input changed for {row['id']}")
    native, wasi = (execution[t] for t in TARGETS)
    built = native["build"] and wasi["build"]
    for side in native, wasi:
        if len(side["runs"]) != (len(cases) if side["build"] else 0):
            raise ValueError("incomplete target record")
        if side["build"] and not execution["check"]:
            raise ValueError("unchecked build")
    ok = [all(target["runs"][i] == {"exit": 0, "out": want + "\n"}
              for target in (native, wasi)) for i, (_, want) in enumerate(cases)] if built else []
    # Supplemental output symptom. This is independent of the frozen source
    # boundary counts and does not change correctness or the decision.
    joined = []
    if built and native == wasi:
        for i, (run, (_, want)) in enumerate(zip(native["runs"], cases, strict=True)):
            if run["exit"] == 0 and "\n" in want and run["out"] == want.replace("\n", "") + "\n":
                joined.append(i + 1)
    return {"built": built, "checked": execution["check"], "error": execution["error"],
            "collapsed_output_inputs": joined,
            "disagreement": native != wasi, "cases_passed": sum(ok), "all_outputs": built and all(ok)}


def signature(row, execution):
    functions = {f["name"]: f for f in execution["functions"]}
    if "main" not in functions:
        return False
    fields = functions["main"]["signature"].split("(", 1)[1].split(")", 1)[0]
    args = [s.split(":") for s in fields.split(",") if s.strip()]
    names = [name.strip() for name, _ in args]
    types = [ty.strip() for _, ty in args]
    if types != row["params"] or (row["names"] and row["names"] != names):
        return False
    if row["helper"]:
        helper = functions.get(row["helper"])
        expected = row["source"].split(" {", 1)[0]
        if not helper or helper["signature"] != expected:
            return False
    return True


def evaluate(plan, row, arm, record, model):
    task = next(t for t in plan["tasks"] if t["id"] == row["id"])
    reply = record["answer"]
    validate(plan, task, arm, reply, model)
    if row["skill"] == "reading":
        return {"passed": reading(reply, row["cases"][0][1])}
    info, code = candidate(row, arm, reply)
    verdict = record["review"]
    if not verdict["safe"]:
        info["rejection"] = "safety review"
    if "rejection" in info:
        if "execution" in record:
            raise ValueError("unexpected execution")
        return dict(info, passed=False)
    execution = record["execution"]
    info.update(outputs(row, code, execution))
    info["signature"] = signature(row, execution)
    info["structure"] = verdict["structure"]
    info["passed"] = (info["all_outputs"] and info["signature"] and info["structure"]
                      and not info["disagreement"])
    return info


def paired(ids, scores, field):
    sets = [{name for name in ids if scores[name, arm].get(field)} for arm in ARMS]
    stock, new = sets
    gains, losses = sorted(new - stock), sorted(stock - new)
    n = len(gains) + len(losses)
    tail = sum(comb(n, k) for k in range(min(len(gains), len(losses)) + 1))
    return {"both": len(stock & new), "neither": len(ids) - len(stock | new),
            "gains": gains, "losses": losses, "net": len(gains) - len(losses),
            "paired_p": min(1, round(2 * tail / 2**n, 6))}


def wilson(passed, n):
    """Descriptive 95% task-level interval. Related tasks are not independent."""
    z = 1.95996398454
    center = (passed + z**2 / 2) / (n + z**2)
    half = z * sqrt(passed * (n - passed) / n + z**2 / 4) / (n + z**2)
    return [round(max(0, center - half), 4), round(min(1, center + half), 4)]


def failure(info):
    if "rejection" in info:
        return info["rejection"]
    if info["disagreement"]:
        return "targets disagree"
    if not info["built"]:
        return info["error"] or "build"
    return ", ".join(label for key, label in [("signature", "signature"), ("structure", "structure"),
                                              ("all_outputs", "output")] if not info[key])


def summarize(rows, records, scores):
    skill = rows[0]["skill"]
    ids = [r["id"] for r in rows]
    fields = ["passed"]
    if skill != "reading":
        fields += ["checked", "built", "all_outputs", "cases_passed", "disagreement",
                   "missing_delimiters", "line_joins", "unexpected_semicolons"]
    if skill == "repair":
        fields.append("exact")
    result = {"pairs": len(rows), "saved_inputs": sum(len(r["cases"]) for r in rows),
              "families": dict(Counter(r["family"] for r in rows)),
              "paired": {f: paired(ids, scores, f) for f in fields if f in ("passed", "built", "exact")}}
    for arm in ARMS:
        group = [scores[name, arm] for name in ids]
        answers = [records[name, arm]["answer"] for name in ids]
        totals = {f: sum(s.get(f, 0) for s in group) for f in fields}
        totals["unfinished"] = sum(r["finish"] != "stop" for r in answers)
        if any(r["usage"] is None for r in answers):
            totals.update(prompt_tokens=None, completion_tokens=None, tokens_per_success=None)
        else:
            token_cost(answers, totals)
        totals["successes"] = [name for name in ids if scores[name, arm]["passed"]]
        totals["wilson95"] = wilson(totals["passed"], len(ids))
        if skill != "reading":
            totals["collapsed_output_inputs"] = {
                name: scores[name, arm]["collapsed_output_inputs"] for name in ids
                if scores[name, arm].get("collapsed_output_inputs")}
            totals["failures"] = {name: failure(scores[name, arm]) for name in ids
                                  if not scores[name, arm]["passed"]}
            totals["delimiter_events"] = {
                name: {key: scores[name, arm][key] for key in
                       ("missing_delimiters", "line_joins", "unexpected_semicolons")}
                for name in ids if any(scores[name, arm].get(k) for k in
                                       ("missing_delimiters", "line_joins", "unexpected_semicolons"))}
        if skill == "repair":
            totals["outside_region"] = [name for name in ids
                                        if scores[name, arm].get("rejection") == "outside one-line edit"]
            totals["whole_copy_ignored"] = [name for name in ids if scores[name, arm].get("whole_copy")]
            totals["one_line_missing_delimiters"] = sum(
                scores[name, arm].get("missing_delimiters", 0) for name in ids
                if name not in totals["outside_region"])
        result[arm] = totals
    return result


def token_cost(answers, totals):
    for key in ("prompt_tokens", "completion_tokens"):
        totals[key] = sum(r["usage"][key] for r in answers)
    cost = totals["prompt_tokens"] + totals["completion_tokens"]
    totals["tokens_per_success"] = round(cost / totals["passed"], 2) if totals["passed"] else None


def read_lines(path):
    return [json.loads(line) for line in path.read_text().splitlines()]


def write_lines(path, items):
    path.write_text("".join(encode(item) + "\n" for item in items))


def collect(plan, rows, answers, runs, output, skills, model):
    if runs:
        references = [{"id": row["id"], "execution": json.loads(
            (runs / f"ref-{row['id']}.json").read_text())} for row in rows]
        write_lines(output / "references.jsonl", references)
    for skill in skills:
        if skill != "reading":
            decisions = json.loads((output / "reviews.json").read_text())[skill]
        items = []
        for arm in ARMS:
            replies = batch(plan, answers, skill, arm, model)
            if skill != "reading":
                review = decisions[arm]
                if digest(encode(replies)) != review["sha256"]:
                    raise ValueError("different batch from reviewed")
            for reply in replies:
                entry = {"answer": reply}
                name = reply["id"]
                if skill != "reading":
                    row = next(r for r in rows if r["id"] == name)
                    entry["review"] = {"safe": name not in review["unsafe"],
                                       "structure": name not in review["structure_failures"]}
                    _, code = candidate(row, arm, reply)
                    if code and entry["review"]["safe"]:
                        entry["execution"] = json.loads((runs / f"{arm}-{name}.json").read_text())
                items.append(entry)
        write_lines(output / f"{skill}.jsonl", items)


def compute(plan, rows, directory, skills, model):
    report = {"protocol_sha256": digest((HERE / "protocol.json").read_text()),
              "compiler_corrections": 0}
    if "writing" in skills:
        references = read_lines(directory / "references.jsonl")
        for row, ref in zip(rows, references, strict=True):
            check = outputs(row, verify_pair(row["source"]), ref["execution"])
            if row["id"] != ref["id"] or not check["all_outputs"] or check["disagreement"]:
                raise ValueError(f"reference mismatch {row['id']}")
        report["verified_references"] = len(rows)
        report["verified_inputs"] = sum(len(row["cases"]) for row in rows)
    for skill in skills:
        subset = [r for r in rows if r["skill"] == skill]
        items = read_lines(directory / f"{skill}.jsonl")
        records = {(r["answer"]["id"], r["answer"]["arm"]): r for r in items}
        if len(records) != len(items) or len(items) != 2 * len(subset):
            raise ValueError(f"missing or duplicate {skill} rows")
        if skill != "reading":
            decisions = json.loads((directory / "reviews.json").read_text())[skill]
            for arm in ARMS:
                review = decisions[arm]
                replies = [records[r["id"], arm]["answer"] for r in subset]
                if digest(encode(replies)) != review["sha256"]:
                    raise ValueError("review binding")
                for r in subset:
                    name = r["id"]
                    if records[name, arm]["review"] != {
                            "safe": name not in review["unsafe"],
                            "structure": name not in review["structure_failures"]}:
                        raise ValueError("adjudication mismatch")
        scores = {(r["id"], a): evaluate(plan, r, a, records[r["id"], a], model)
                  for r in subset for a in ARMS}
        report[skill] = summarize(subset, records, scores)
    if model == REPEAT:
        # A repeat is reported separately and cannot trigger another run.
        report["repeat_model"] = model
    elif skills == SKILLS:
        gains = [report[s]["paired"]["passed"]["net"] for s in skills]
        target = all(report[s]["newline"]["passed"] >= 26 for s in ("reading", "writing"))
        candidate = target and min(gains) >= 0 and max(gains) >= 3
        incomplete = any(report[s][a].get("disagreement") or report[s][a]["prompt_tokens"] is None
                         for s in skills for a in ARMS)
        report["decision"] = "defer" if incomplete else ("repeat required" if candidate else "keep")
        report["repeat_triggered"] = candidate and not incomplete
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reading-only", action="store_true")
    parser.add_argument("--model", choices=[PRIMARY, REPEAT], default=PRIMARY)
    parser.add_argument("--collect", type=Path, help="Directory of saved replies")
    parser.add_argument("--runs", type=Path, help="Directory of isolated measurements")
    parser.add_argument("--directory", type=Path, default=HERE)
    args = parser.parse_args()
    plan = frozen()
    rows, _ = select()
    skills = ("reading",) if args.reading_only else SKILLS
    output = args.directory / "results.json"
    if args.collect and output.exists():
        previous = json.loads(output.read_text())
        if previous.get("repeat_model", PRIMARY) != args.model:
            parser.error("use a fresh directory per model")
        if args.reading_only and "writing" in previous:
            parser.error("use a fresh directory for partial results")
    if args.collect:
        collect(plan, rows, args.collect, args.runs, args.directory, skills, args.model)
    result = compute(plan, rows, args.directory, skills, args.model)
    if args.collect:
        output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
    else:
        saved = json.loads(output.read_text())
        if args.reading_only:
            saved = {key: saved[key] for key in result}
        if result != saved:
            raise ValueError("saved totals differ")
    for skill in skills:
        print(skill, *(result[skill][arm]["passed"] for arm in ARMS), result[skill]["paired"]["passed"])
