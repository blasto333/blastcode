"""Score frozen replies after source inspection and isolated Linux/WASI verification."""

import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path

from dialect import DialectError, canonical_operations, to_canonical, validate_canonical
from experiment import HERE, SKILLS, digest, repair_program, requests, source_for, stable_json, verify_freeze
from score import exact_reading, paired_summary, program_source, repair_source, verify_signatures


def read_inputs():
    path = HERE / "cases.json"
    cases = json.loads(path.read_text())
    verify_freeze(json.loads((HERE / "protocol.json").read_text()), path, cases)
    return cases


def disposition(skill, case, arm, text):
    if skill == "repair":
        clean, damaged, span = repair_program(case, arm)
        surface, exact = repair_source(text, damaged, clean, span)
    else:
        surface, exact = program_source(text), None
    try:
        lowered = validate_canonical(surface) if arm == "namespace" else to_canonical(surface)
    except DialectError:
        return None, exact
    return lowered, exact


def file_records(cases, location):
    saved = {}
    if location.is_file():
        with location.open(encoding="utf-8") as records:
            for line in records:
                row = json.loads(line)
                key = (row["skill"], row["id"], row["condition"])
                if key in saved:
                    raise ValueError(f"Duplicate answer in recorded data: {key}")
                saved[key] = row
    for skill, case, arm, payload in requests(cases):
        path = location / f"{skill}--{case['id']}--{arm}.json"
        identity = {"skill": skill, "id": case["id"], "family": case["family"], "condition": arm,
                    "request_sha256": digest(stable_json(payload))}
        record = json.loads(path.read_text()) if path.is_file() else saved.pop((skill, case["id"], arm), None)
        if record is not None:
            if any(record[key] != value for key, value in identity.items()):
                raise ValueError(f"Answer from a different request: {path}")
            fields = ("text", "finish", "prompt_tokens", "completion_tokens", "seconds", "error")
            yield case, dict(identity, **{key: record[key] for key in fields if key in record})
        else:
            yield case, dict(identity, text=None, finish="not_run", prompt_tokens=None, completion_tokens=None)
    if saved:
        raise ValueError("Recorded data contains answers outside the frozen plan")


def doc_passes(doc, case):
    helper_signature = case.get("required_helper_signature")
    helpers = {case["required_helpers"][0]: helper_signature} if helper_signature else {}
    if not verify_signatures(doc, {"main": case["params"]}, helpers):
        return False
    param_names = case.get("param_names")
    if param_names is None:
        return True
    main, = [row["signature"] for row in doc["functions"] if row["name"] == "main"]
    fields = main.partition("(")[2].partition(")")[0]
    return [field.split(":", 1)[0].strip() for field in fields.split(",") if field] == param_names


def inline_passes(checked):
    native = checked["native"]["tests"]
    wasi = checked["wasi"]["tests"]
    if wasi is None:
        return native["status"] == 1 and json.loads(native["stdout"]).get("code") == "no_tests"
    return native["status"] == 0 and wasi["status"] == 0


def execute_checked(lowered, saved_cases):
    from sandbox import verify

    checked = verify(lowered, [args for args, _ in saved_cases])
    targets = [checked[arm] for arm in ("native", "wasi")]
    native_built, wasi_built = (target is not None and target["build"]["status"] == 0 for target in targets)
    outcome = {"built": native_built and wasi_built, "native_built": native_built, "wasi_built": wasi_built,
               "inputs_total": len(saved_cases), "inputs_passed": 0, "target_disagreements": None}
    if outcome["built"]:
        individual = [
            [got["status"] == 0 and got["stdout"] == expected + "\n"
             for got, (_, expected) in zip(target["runs"], saved_cases, strict=True)]
            for target in targets
        ]
        matched = list(zip(*individual, strict=True))
        outcome.update(inputs_passed=sum(a and b for a, b in matched),
                       target_disagreements=sum(a != b for a, b in matched))
    else:
        try:
            outcome["compiler_code"] = json.loads(checked["check"]["stdout"] or "{}").get("code")
        except json.JSONDecodeError:
            outcome["compiler_code"] = None
    return checked, outcome


def evaluate_one(case, record, reviews):
    skill, arm, text = (record[key] for key in ("skill", "condition", "text"))
    row = dict(record, correct=False, built=None if skill == "reading" else False,
               exact_restoration=False if skill == "repair" else None)
    if record["finish"] != "stop" or not isinstance(text, str):
        row["outcome"] = record["finish"]
        return row
    if skill == "reading":
        row["correct"] = exact_reading(text, case["out"])
        row["outcome"] = "passed" if row["correct"] else "output"
        return row
    try:
        lowered, exact = disposition(skill, case, arm, text)
    except ValueError:
        row["outcome"] = "protected_code_or_edit"
        return row
    if skill == "repair":
        row["exact_restoration"] = exact
        row["raw_exact_restoration"] = text == source_for(case["source"], arm)
    if lowered is None:
        row["outcome"] = "dialect"
        return row
    review = reviews.get(record["request_sha256"])
    if review is None or review["reply_sha256"] != digest(text):
        raise ValueError(f"Missing source review for {skill}/{case['id']}/{arm}")
    if not review["safe_to_check"]:
        row["outcome"] = "review_rejected"
        return row

    checked, outcome = execute_checked(lowered, case["cases"])
    row.update(outcome)
    if not row["built"]:
        row["outcome"] = "compile"
        return row
    docs = checked["doc"]
    signature = docs["status"] == 0 and doc_passes(json.loads(docs["stdout"]), case)
    checks = {
        "signature": signature,
        "inline_tests": inline_passes(checked),
        "output": row["inputs_passed"] == row["inputs_total"],
        "requirements": review["required_calls_and_loops"],
    }
    row["correct"] = all(checks.values())
    row["required_text_used"] = bool(canonical_operations(lowered).intersection(case["operations"]))
    row["outcome"] = next((name for name, ok in checks.items() if not ok), "passed")
    return row


def verification_cases(cases):
    for skill in SKILLS:
        for case in cases[skill]:
            source = case["reference"] if skill == "writing" else case["source"]
            saved = [[case["args"], case["out"]]] if skill == "reading" else case["cases"]
            receiver = source_for(source, "receiver")
            # All selected lowerings are byte-identical to their trusted references.
            if to_canonical(receiver) != source:
                raise ValueError(f"Frozen reference changed on round trip: {case['id']}")
            yield skill, case["id"], validate_canonical(source), saved


def verify_reference(item):
    skill, identifier, source, saved = item
    checked, outcome = execute_checked(source, saved)
    return {"skill": skill, "id": identifier, **outcome,
            "passed": outcome["built"] and outcome["inputs_passed"] == len(saved) and inline_passes(checked)}


def summarize(rows, cases, skills):
    expected = {skill: [case["id"] for case in cases[skill]] for skill in skills}
    summary = paired_summary(rows, expected)
    for skill in skills:
        for arm, group in summary[skill]["conditions"].items():
            selected = [row for row in rows if row["skill"] == skill and row["condition"] == arm]
            group["outcomes"] = dict(Counter(row["outcome"] for row in selected))
            group["replies_received"] = sum(isinstance(row["text"], str) for row in selected)
            if skill != "reading":
                for target in ("native", "wasi"):
                    group[f"{target}_built"] = sum(row.get(f"{target}_built", False) for row in selected)
            if skill == "writing":
                group["correct_with_reference_operation"] = sum(row["correct"] and row["required_text_used"]
                                                                for row in selected)
            if skill == "repair":
                group["raw_exact_restoration"] = sum(row.get("raw_exact_restoration", False) for row in selected)
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--jobs", type=int, default=2)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("references", help="Verify pinned references on both targets")
    report = commands.add_parser("report", help="Recompute counts from saved scored records without executing any source")
    report.add_argument("records", type=Path)
    compile_replies = commands.add_parser("replies", help="Score each frozen answer against its saved cases")
    compile_replies.add_argument("--replies", type=Path, required=True, help="Raw capture directory or recorded JSONL")
    compile_replies.add_argument("--reviews", type=Path, required=True)
    compile_replies.add_argument("--out", type=Path, required=True)
    compile_replies.add_argument("--skill", choices=SKILLS)
    args = parser.parse_args()
    cases = read_inputs()
    if args.command == "report":
        with args.records.open(encoding="utf-8") as records:
            rows = [json.loads(line) for line in records]
        skills = [skill for skill in SKILLS if any(row["skill"] == skill for row in rows)]
        print(json.dumps(summarize(rows, cases, skills), ensure_ascii=False, indent=2))
        return
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        if args.command == "references":
            for row in pool.map(verify_reference, verification_cases(cases)):
                print(stable_json(row), flush=True)
            return
        reviews = json.loads(args.reviews.read_text())
        selected = (item for item in file_records(cases, args.replies)
                    if args.skill is None or item[1]["skill"] == args.skill)
        rows = []
        for row in pool.map(lambda item: evaluate_one(*item, reviews), selected):
            rows.append(row)
            print(row["skill"], row["id"], row["condition"], row["outcome"], flush=True)
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "records.jsonl").write_text("".join(stable_json(row) + "\n" for row in rows), encoding="utf-8")
    skills = (args.skill,) if args.skill else SKILLS
    summary = summarize(rows, cases, skills)
    (args.out / "results.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
