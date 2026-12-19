"""Execute only approved program replies, or audit evidence without executing it."""
import argparse
from base64 import b64decode
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from experiment import CONDITIONS, HERE, PLAN, digest, dump
from score import paired_summary, program_source, repair_gate, score_program, score_reading
from spelling import SpellingError, translate


def key(row):
    return row["skill"], row["id"], row["condition"]


def index(rows):
    indexed = {}
    for row in rows:
        row_key = key(row)
        if row_key in indexed:
            raise ValueError(f"Duplicate record: {row_key}")
        indexed[row_key] = row
    return indexed


def stopped(reply):
    return reply is not None and reply.get("finish") == "stop"


def approved_source(reply, review, skill, condition, arm):
    if not stopped(reply):
        return None, None, "missing, failed or unfinished reply"
    text = reply["text"]
    repair = None
    if skill == "repair":
        repair = repair_gate(
            text, arm["damaged_source"], arm["reference"], arm["editable_span"], condition,
        )
    source = program_source(text)
    if review is None or review["source_sha256"] != digest(source.encode()):
        raise ValueError(f"Stopped program reply needs source-matched inspection: {key(reply)}")
    if type(review["safe"]) is not bool or type(review["uses_feature"]) is not bool:
        raise ValueError(f"Review needs boolean dispositions: {key(reply)}")
    if not review["safe"]:
        return None, repair, "source safety review failed"
    if repair is not None and not (repair["protected_code"] and repair["valid_replacement"]):
        return None, repair, "repair failed protected source or replacement gate"
    try:
        # A shared-syntax writing reply can build, but it cannot count as complete
        # unless the reviewed output uses the measured feature.
        return translate(source, condition, require_feature=skill == "repair"), repair, None
    except SpellingError as error:
        return None, repair, str(error)


def iter_pairs(plan):
    for skill, pairs in plan["pairs"].items():
        for pair in pairs:
            for condition in CONDITIONS:
                yield skill, pair, condition


def load_inputs(reply_path, review_path, plan):
    replies = index(json.loads(line) for line in reply_path.read_text(encoding="utf-8").split("\n")
                    if line)
    reviews = index(json.loads(review_path.read_bytes()))
    planned = {(skill, pair["id"], condition): pair["arms"][condition]["request_sha256"]
               for skill, pair, condition in iter_pairs(plan)}
    for ident, reply in replies.items():
        if ident not in planned or reply["request_sha256"] != planned[ident]:
            raise ValueError(f"Unmatched request record: {ident}")
    for ident in reviews:
        if ident not in planned or ident[0] == "reading" or not stopped(replies.get(ident)):
            raise ValueError(f"Unmatched review record: {ident}")
    return replies, reviews


def execute(args, plan, replies, reviews):
    command = [
        sys.executable, "-IB", str(HERE / "run_isolated.py"), "--reviewed",
        "--blasto", str(args.blasto), "--toolchain", str(args.toolchain), "--node", str(args.node),
        "--image", args.image, "--scratch", str(args.scratch),
    ]
    jobs = []
    for skill, pair, condition in iter_pairs(plan):
        if skill == "reading":
            continue
        ident = skill, pair["id"], condition
        arm = pair["arms"][condition]
        source, _, _ = approved_source(replies.get(ident), reviews.get(ident), skill, condition, arm)
        if source is not None:
            jobs.append((ident, source, [case["args"] for case in pair["cases"]]))

    def run(job):
        (skill, task_id, condition), source, inputs = job
        with tempfile.TemporaryDirectory(dir=args.scratch) as scratch:
            program = Path(scratch) / "candidate.blasto"
            cases = Path(scratch) / "cases.json"
            program.write_bytes(source.encode())
            dump(cases, inputs)
            errors = []
            execution = None
            for _ in range(2):
                try:
                    result = subprocess.run(
                        [*command, "--source", str(program), "--cases", str(cases)],
                        capture_output=True, timeout=115,
                    )
                    if result.returncode != 0:
                        errors.append(result.stderr[:1024].decode(errors="replace"))
                        continue
                    execution = json.loads(result.stdout)
                    break
                except (OSError, subprocess.TimeoutExpired, ValueError) as error:
                    errors.append(f"{type(error).__name__}: {error}")
        return {
            "skill": skill, "id": task_id, "condition": condition,
            "lowered_sha256": digest(source.encode()), "execution": execution,
            "infrastructure_errors": errors,
        }

    with args.output.open("x", encoding="utf-8", newline="\n") as output:
        with ThreadPoolExecutor(max_workers=args.jobs) as executor:
            for row in executor.map(run, jobs):
                output.write(json.dumps(row, ensure_ascii=False) + "\n")
                output.flush()
                print(*key(row), flush=True)


def signature_matches(execution, parameters):
    if execution is None or execution["doc"]["returncode"] != 0:
        return False
    doc = json.loads(b64decode(execution["doc"]["stdout_b64"], validate=True))
    signatures = [item["signature"] for item in doc["functions"] if item["name"] == "main"]
    return len(signatures) == 1 and re.sub(r"\s+", "", signatures[0]) == re.sub(
        r"\s+", "", f"fn main({parameters})",
    )


def summarize(args, plan, replies, reviews):
    executions = index(json.loads(line) for line in args.executions.read_text(encoding="utf-8").split("\n")
                       if line)
    rows = []
    for skill, pair, condition in iter_pairs(plan):
        ident = skill, pair["id"], condition
        arm = pair["arms"][condition]
        reply = replies.get(ident)
        model_reply = reply if reply is not None and "text" in reply else None
        expected = [case["expected"] for case in pair["cases"]]
        infra_failed = False
        if skill == "reading":
            metrics = score_reading(model_reply, expected[0].removesuffix("\n"))
            reason = reply.get("error") if reply else "missing reply"
        else:
            review = reviews.get(ident)
            source, repair, reason = approved_source(reply, review, skill, condition, arm)
            executed = executions.pop(ident, None)
            if (source is None) != (executed is None):
                raise ValueError(f"Execution availability does not match reviewed source: {ident}")
            execution = None
            if executed is not None:
                if digest(source.encode()) != executed["lowered_sha256"]:
                    raise ValueError(f"Execution/source hash mismatch: {ident}")
                execution = executed["execution"]
                infra_failed = execution is None
                if infra_failed:
                    reason = "isolation infrastructure did not return a measurement"
            signature = signature_matches(execution, pair["main_parameters"])
            metrics = score_program(
                model_reply, expected, execution,
                review_ok=review is not None and review["safe"],
                structure_ok=signature and review["uses_feature"],
                repair=repair,
            )
        rows.append({
            "skill": skill, "id": pair["id"], "condition": condition,
            "family": pair["family"], "gate_note": reason, "infrastructure_failed": infra_failed, **metrics,
        })
    if executions:
        raise ValueError(f"Unexpected execution records: {sorted(executions)}")
    ids = {skill: [pair["id"] for pair in pairs] for skill, pairs in plan["pairs"].items()}
    summary = paired_summary(rows, ids)
    for skill, pairs in plan["pairs"].items():
        summary[skill]["families"] = dict(Counter(pair["family"] for pair in pairs))
    selection_bytes = (HERE / "selection.json").read_bytes()
    if digest(selection_bytes) != plan["selection_sha256"]:
        raise ValueError("Selection differs from frozen plan")
    selection = json.loads(selection_bytes)
    exclusions = {}
    for corpus in selection["corpora"]:
        exclusions.setdefault(corpus["kind"], Counter()).update(corpus["excluded"])
    report = {
        "schema": "blasto.syntax-lab.01.v1",
        "protocol_sha256": digest(PLAN.read_bytes()),
        "model": plan["model"], "compiler_and_data_commit": plan["compiler_and_data_commit"],
        "evidence_sha256": {
            name: digest(path.read_bytes()) for name, path in (
                ("replies", args.replies), ("review", args.review), ("executions", args.executions),
            )
        },
        "excluded": exclusions, "paired": summary, "results": rows,
    }
    dump(args.output, report)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    run = commands.add_parser("execute")
    run.add_argument("--blasto", type=Path, required=True)
    run.add_argument("--toolchain", type=Path, required=True)
    run.add_argument("--node", type=Path, required=True)
    run.add_argument("--image", required=True)
    run.add_argument("--scratch", type=Path, required=True)
    run.add_argument("--jobs", type=int, choices=range(1, 5), default=1)
    audit = commands.add_parser("summarize")
    audit.add_argument("--executions", type=Path, required=True)
    for command in (run, audit):
        command.add_argument("--replies", type=Path, required=True)
        command.add_argument("--review", type=Path, required=True)
        command.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    plan = json.loads(PLAN.read_bytes())
    replies, reviews = load_inputs(args.replies, args.review, plan)
    if args.command == "execute":
        execute(args, plan, replies, reviews)
    else:
        summarize(args, plan, replies, reviews)


if __name__ == "__main__":
    main()
