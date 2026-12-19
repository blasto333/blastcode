"""Recompute paired results from saved evidence. No compiler, containers or model."""
import argparse
from collections import Counter
import json
from math import comb
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from experiment import ARMS, HERE, SKILLS, digest, encode, frozen, select, verify_pair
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
    return {"built": built, "checked": execution["check"], "error": execution["error"],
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


def evaluate(plan, row, arm, record):
    task = next(t for t in plan["tasks"] if t["id"] == row["id"])
    reply = record["answer"]
    validate(plan, task, arm, reply)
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
    info["passed"] = (info["all_outputs"] and info["signature"] and verdict["structure"]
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
        for key in ("prompt_tokens", "completion_tokens"):
            totals[key] = sum(r["usage"][key] for r in answers)
        cost = totals["prompt_tokens"] + totals["completion_tokens"]
        totals["tokens_per_success"] = round(cost / totals["passed"], 2) if totals["passed"] else None
        totals["successes"] = [name for name in ids if scores[name, arm]["passed"]]
        if skill != "reading":
            totals["delimiter_events"] = {
                name: {key: scores[name, arm][key] for key in
                       ("missing_delimiters", "line_joins", "unexpected_semicolons")}
                for name in ids if any(scores[name, arm][k] for k in
                                       ("missing_delimiters", "line_joins", "unexpected_semicolons"))}
        result[arm] = totals
    return result


def read_lines(path):
    return [json.loads(line) for line in path.read_text().splitlines()]


def write_lines(path, items):
    path.write_text("".join(encode(item) + "\n" for item in items))


def collect(plan, rows, answers, runs, output, skills):
    if runs:
        references = [{"id": row["id"], "execution": json.loads(
            (runs / f"ref-{row['id']}.json").read_text())} for row in rows]
        write_lines(output / "references.jsonl", references)
    for skill in skills:
        if skill != "reading":
            decisions = json.loads((output / "reviews.json").read_text())[skill]
        items = []
        for arm in ARMS:
            replies = batch(plan, answers, skill, arm)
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


def compute(plan, rows, directory, skills):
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
        scores = {(r["id"], a): evaluate(plan, r, a, records[r["id"], a]) for r in subset for a in ARMS}
        report[skill] = summarize(subset, records, scores)
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reading-only", action="store_true")
    parser.add_argument("--collect", type=Path, help="Directory of saved replies")
    parser.add_argument("--runs", type=Path, help="Directory of isolated measurements")
    parser.add_argument("--directory", type=Path, default=HERE)
    args = parser.parse_args()
    plan = frozen()
    rows, _ = select()
    skills = ("reading",) if args.reading_only else SKILLS
    if args.collect:
        collect(plan, rows, args.collect, args.runs, args.directory, skills)
    result = compute(plan, rows, args.directory, skills)
    output = args.directory / "results.json"
    if args.collect:
        output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
    elif result != json.loads(output.read_text()):
        raise ValueError("saved totals differ")
    for skill in skills:
        print(skill, *(result[skill][arm]["passed"] for arm in ARMS), result[skill]["paired"]["passed"])
