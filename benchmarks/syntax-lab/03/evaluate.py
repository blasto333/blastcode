"""Prepare reviewed sandbox inputs and score session 03 records as data."""

import argparse
from collections import Counter
from functools import cache
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import experiment
from adapter import translate
from correct import apply_edits
from repair_cases import repair_case
from score import (
    answer_source, inspect_source, javascript_drift, paired_summary, read_exact,
    write_requirements,
)


def tasks(skill):
    return experiment.read_json(experiment.DATA / experiment.SUITES[skill])


def cases():
    for skill in experiment.SUITES:
        for task in tasks(skill):
            for condition in experiment.KEYWORDS:
                yield f"{skill}-{task['id']}-{condition}", skill, task, condition


def sandbox_input(key, skill, task, source, *, check_only=False):
    item = {
        "id": key,
        "source": source,
        "source_sha256": experiment.sha256(source),
        "cases": [] if check_only else experiment.cases_for(skill, task),
    }
    if check_only:
        item["check_only"] = True
    elif skill == "writing":
        item["params"] = task["params"]
        if task.get("helper"):
            item["helper"] = task["helper"]
    return item


def preflight():
    for key, skill, task, condition in cases():
        variant = experiment.spelling(task["source"], condition)
        source = translate(variant, from_keyword=condition, to_keyword="fn")
        yield sandbox_input(key, skill, task, source)
        if skill == "repair":
            damaged = repair_case(task, condition).broken
            broken = translate(damaged, from_keyword=condition, to_keyword="fn")
            yield sandbox_input(key + "-broken", skill, task, broken, check_only=True)


def read_jsonl(path):
    records = {}
    if path is None:
        return records
    with path.open(encoding="utf-8") as stream:
        for line in stream:
            record = json.loads(line)
            key = record["id"]
            if key in records:
                raise ValueError(f"{path}: duplicate ID {key}")
            records[key] = record
    return records


def emit_jsonl(records):
    for record in records:
        print(json.dumps(record, ensure_ascii=False))


def verify_validation(batch, results, *, require_all=False):
    if set(results) - set(batch):
        raise ValueError("Validator returned IDs outside the reviewed batch")
    if require_all and set(batch) - set(results):
        raise ValueError("Validator results are missing reviewed inputs")
    for key, result in results.items():
        item = batch[key]
        if (result["source_sha256"] != item["source_sha256"]
                or result["cases"] != len(item["cases"])):
            raise ValueError(f"{key}: validator record does not match its reviewed input")


def all_inputs_pass(result):
    return (
        result["compiled"] and result["passed"] == result["cases"]
        and set(result["targets"]) == {"native", "wasi"}
        and all(target.get("embedded_tests", {}).get("passed", True)
                for target in result["targets"].values())
        and all(not outcome["stderr"] and not outcome["stderr_truncated"]
                for target in result["targets"].values() for outcome in target["cases"])
    )


def check_preflight(results):
    batch = {item["id"]: item for item in preflight()}
    verify_validation(batch, results, require_all=True)
    failures = []
    for key, item in batch.items():
        result = results[key]
        if item.get("check_only"):
            diagnostic = result["diagnostic"] or {}
            passed = (
                result["check_passed"] is False and result["compiled"] is False
                and not result["targets"] and diagnostic.get("ok") is False
                and diagnostic.get("code") in {"parse", "compile"}
                and not result["check"]["timed_out"]
            )
        else:
            passed = all_inputs_pass(result)
            if "params" in item:
                passed = passed and result.get("params_match") is True
            if item.get("helper"):
                passed = passed and result.get("helper_used") is True
        if not passed:
            failures.append(key)
    if failures:
        raise ValueError(f"Trusted preflight failed: {', '.join(failures)}")
    broken = sum(item.get("check_only", False) for item in batch.values())
    return {
        "trusted_both_target_passes": len(batch) - broken,
        "trusted_corruptions_rejected": broken,
        "opposite_spellings_rejected_by_adapter": len(batch) - broken,
    }


@cache
def verify_inference_commit(commit):
    if not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise ValueError("Expected a full inference commit")
    plan = experiment.PLAN.relative_to(experiment.ROOT).as_posix()
    freeze = experiment.git("log", "-1", "--format=%H", "--", plan).strip()
    if not freeze or experiment.git("merge-base", freeze.decode(), commit).strip() != freeze:
        raise ValueError("Inference commit does not descend from the freeze")
    for name in ("experiment.py", "adapter.py", "repair_cases.py", "protocol.json", "score.py",
                 "validate.py"):
        path = experiment.HERE / name
        relative = path.relative_to(experiment.ROOT).as_posix()
        if experiment.git("show", f"{commit}:{relative}") != path.read_bytes():
            raise ValueError(f"Inference commit differs from the frozen implementation: {relative}")


def raw_replies(directory):
    replies = {}
    protocol_digest = experiment.sha256(experiment.PLAN.read_bytes())
    for key, skill, task, condition in cases():
        path = directory / (key + ".json")
        interrupted = not path.is_file()
        if interrupted:
            path = path.with_suffix(".attempt")
        if not path.is_file():
            continue
        reply = experiment.read_json(path)
        request = experiment.request(skill, task, condition)
        if (
            (reply["skill"], reply["id"], reply["condition"], reply["family"])
            != (skill, task["id"], condition, task["group"])
            or reply["request_sha256"] != experiment.sha256(experiment.encode(request))
            or reply["protocol_sha256"] != protocol_digest
        ):
            raise ValueError(f"{path}: reply does not match its frozen request")
        verify_inference_commit(reply["inference_commit"])
        if interrupted:
            reply["error"] = "Result absent after the recorded attempt"
        elif "error" not in reply and not isinstance(reply["text"], str):
            raise ValueError(f"{path}: expected a text reply")
        replies[key] = reply
    return replies


def inspect_candidate(key, skill, task, condition, candidate, reply_sha256, *, normalized=False):
    flags = inspect_source(candidate)
    if skill == "repair" and not repair_case(task, condition).protected_code_matches(candidate):
        flags.append("protected_code_changed")
    try:
        source = translate(
            candidate, from_keyword="fn" if normalized else condition, to_keyword="fn",
        )
    except ValueError as error:
        source = None
        flags.append("declaration_syntax")
        dialect_error = str(error)
    else:
        dialect_error = None
    review = {
        "id": key,
        "reply_sha256": reply_sha256,
        "candidate_sha256": experiment.sha256(candidate),
        "source_sha256": experiment.sha256(source) if source is not None else None,
        "source": candidate,
        "normalized_source": source,
        "holds": flags,
        "dialect_error": dialect_error,
        "approved": False if flags else None,
        "behavior_pass": None,
        "signature_pass": None,
        "requires_behavior_review": skill == "writing" and bool(task.get("helper") or task.get("loop")),
        "reviewer": None,
        "reason": ", ".join(flags) if flags else None,
    }
    item = sandbox_input(key, skill, task, source) if not flags else None
    return review, item


def inspections(replies):
    for key, skill, task, condition in cases():
        if skill == "reading" or key not in replies or "error" in replies[key]:
            continue
        text = replies[key]["text"]
        source = answer_source(text)
        review, item = inspect_candidate(
            key, skill, task, condition, source, experiment.sha256(text),
        )
        review["outer_fence_removed"] = source != text
        review["javascript_drift"] = javascript_drift(text)
        yield key, (review, item)


def reviewed_batch(candidates, decisions):
    if set(decisions) - set(candidates):
        raise ValueError("Review contains unknown candidate IDs")
    batch = {}
    for key, (candidate, item) in candidates.items():
        decision = decisions.get(key)
        if decision is None:
            continue
        if any(decision[field] != candidate[field]
               for field in ("reply_sha256", "candidate_sha256", "source_sha256")):
            raise ValueError(f"{key}: review hashes differ from the candidate")
        if decision["approved"] is True:
            if not item or not (isinstance(decision["reviewer"], str)
                                and decision["reviewer"].strip()):
                raise ValueError(f"{key}: approval requires eligible source and a named inspector")
            batch[key] = item
        elif decision["approved"] is not None and decision["approved"] is not False:
            raise ValueError(f"{key}: approval must be true, false, or null")
    return batch


def edit_inspections(replies, first_batch, validation):
    for key, skill, task, condition in cases():
        result = validation.get(key)
        if skill != "writing" or not result or result["check_passed"]:
            continue
        edits = (result["diagnostic"] or {}).get("edits")
        if not edits:
            continue
        source = first_batch[key]["source"]
        candidate = apply_edits(source, edits)
        review, item = inspect_candidate(
            key + "-compiler", skill, task, condition, candidate,
            experiment.sha256(replies[key]["text"]), normalized=True,
        )
        review["first_normalized_source_sha256"] = experiment.sha256(source)
        review["compiler_edits"] = edits
        review["javascript_drift"] = javascript_drift(candidate)
        yield review["id"], (review, item)


def parameter_names(source):
    match = re.search(r"\bmain\s*\(([^)]*)\)", source)
    if match is None:
        return None
    return [param.split(":", 1)[0].strip() for param in match[1].split(",") if param.strip()]


def write_outcome(task, result, decision, finished):
    manual = decision.get("behavior_pass")
    requirements = write_requirements(
        task, result.get("docs"), result.get("affected"), manual_pass=manual,
    )
    functions = (result.get("docs") or {}).get("functions", [])
    main = next((entry["signature"] for entry in functions if entry["name"] == "main"), "")
    requirements["names_match"] = parameter_names(main) == parameter_names(task["source"])
    requirements["signature_review_pass"] = decision.get("signature_pass") is not False
    requirements["passed"] = all(value for name, value in requirements.items() if name != "passed")
    if not finished or not all_inputs_pass(result):
        return requirements, False
    if manual is None and "behavior_review_pass" in requirements:
        other_checks = [value for name, value in requirements.items()
                        if name not in ("behavior_review_pass", "passed")]
        if all(other_checks):
            return requirements, None
    return requirements, requirements["passed"]


def strict_match(case):
    return case["matched"] and not case["stderr"] and not case["stderr_truncated"]


def program_outcome(row, skill, task, condition, candidate, decision, result, finished):
    row.update(
        holds=candidate["holds"], dialect_error=candidate["dialect_error"],
        source_sha256=candidate["source_sha256"], review=decision.get("reviewer"),
        outer_fence_removed=candidate["outer_fence_removed"], compiled=None,
    )
    if skill == "repair":
        repair = repair_case(task, condition)
        row["protected_code"] = repair.protected_code_matches(candidate["source"])
        row["exact_restoration"] = finished and repair.exact_restoration(candidate["source"])
    if candidate["holds"] or decision.get("approved") is False:
        row.update(passed=False, compiled=False, status="withheld",
                   reason=decision.get("reason") or candidate["reason"])
    elif result is None:
        status = "validation_unobserved" if decision.get("approved") else "review_pending"
        row.update(passed=False if not finished else None, status=status)
    else:
        row["targets"] = {
            name: {"compiled": target["compiled"],
                   "inputs_matched": [strict_match(case) for case in target["cases"]]}
            for name, target in result["targets"].items()
        }
        native = row["targets"].get("native", {}).get("inputs_matched", [])
        wasi = row["targets"].get("wasi", {}).get("inputs_matched", [])
        row.update(compiled=result["compiled"], saved_inputs_passed=sum(a and b for a, b in zip(native, wasi)),
                   saved_inputs=result["cases"], status="scored")
        if skill == "writing":
            row["requirements"], row["passed"] = write_outcome(task, result, decision, finished)
            if row["passed"] is None:
                row["status"] = "behavior_review_pending"
        else:
            row["passed"] = finished and row["protected_code"] and all_inputs_pass(result)
        if not result["check_passed"]:
            row["diagnostic_code"] = (result["diagnostic"] or {}).get("code")


def compiler_only_outcome(row, edit_entry, decision, result, task, finished):
    row["compiler_only_passed"] = row["passed"]
    if edit_entry is None:
        return
    edit, item = edit_entry
    row["compiler_only"] = {
        "edits": edit["compiler_edits"],
        "source_sha256": edit["source_sha256"],
        "review": decision.get("reviewer"),
        "holds": edit["holds"],
        "compiled": result["compiled"] if result else None,
    }
    if result:
        checks, passed = write_outcome(task, result, decision, finished)
        row["compiler_only"].update(requirements=checks, passed=passed)
        row["compiler_only_passed"] = passed
    elif item and decision.get("approved") is not False:
        row["compiler_only_passed"] = None if finished else False


def report(replies, candidates, first_review, validation, edit_candidates, edit_review, edited):
    details = []
    for key, skill, task, condition in cases():
        row = {"skill": skill, "id": task["id"], "condition": condition, "family": task["group"],
               "passed": None, "status": "reply_unobserved"}
        details.append(row)
        reply = replies.get(key)
        if not reply:
            continue
        if "error" in reply:
            row.update(passed=False, status="inference_failed", request_sha256=reply["request_sha256"],
                       inference_error=reply["error"])
            continue
        text = reply["text"]
        finished = reply["finish_reason"] == "stop"
        row.update(
            finish_reason=reply["finish_reason"], request_sha256=reply["request_sha256"],
            reply_sha256=experiment.sha256(text), prompt_tokens=reply["usage"]["prompt_tokens"],
            completion_tokens=reply["usage"]["completion_tokens"],
            javascript_drift=javascript_drift(text),
        )
        if skill == "reading":
            row.update(passed=finished and read_exact(text, task["expected"]), status="scored")
            continue
        program_outcome(row, skill, task, condition, candidates[key][0],
                        first_review.get(key, {}), validation.get(key), finished)
        if skill == "writing":
            edit_key = key + "-compiler"
            compiler_only_outcome(
                row, edit_candidates.get(edit_key), edit_review.get(edit_key, {}),
                edited.get(edit_key), task, finished,
            )

    families = {
        skill: dict(Counter(task["group"] for task in tasks(skill))) for skill in experiment.SUITES
    }
    return {"families": families, "summary": paired_summary(details), "rows": details}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=(
        "preflight", "check-preflight", "inspect", "batch", "inspect-edits", "batch-edits", "report",
    ))
    parser.add_argument("--raw", type=Path)
    parser.add_argument("--review", type=Path)
    parser.add_argument("--validation", type=Path)
    parser.add_argument("--edit-review", type=Path)
    parser.add_argument("--edit-validation", type=Path)
    args = parser.parse_args()
    if experiment.read_json(experiment.PLAN) != experiment.frozen_plan():
        parser.error("the current suites, requests or scoring differ from the frozen protocol")
    if args.action == "preflight":
        emit_jsonl(preflight())
        return
    if args.action == "check-preflight":
        print(json.dumps(check_preflight(read_jsonl(args.validation)), indent=2))
        return
    if args.raw is None or not args.raw.is_dir():
        parser.error("--raw must be the reply directory")
    replies = raw_replies(args.raw)
    candidates = dict(inspections(replies))
    if args.action == "inspect":
        emit_jsonl(entry[0] for entry in candidates.values())
        return
    decisions = read_jsonl(args.review)
    first_batch = reviewed_batch(candidates, decisions)
    if args.action == "batch":
        emit_jsonl(first_batch.values())
        return
    validation = read_jsonl(args.validation)
    verify_validation(first_batch, validation)
    edits = dict(edit_inspections(replies, first_batch, validation))
    if args.action == "inspect-edits":
        emit_jsonl(entry[0] for entry in edits.values())
        return
    edit_decisions = read_jsonl(args.edit_review)
    edited_batch = reviewed_batch(edits, edit_decisions)
    if args.action == "batch-edits":
        emit_jsonl(edited_batch.values())
        return
    edited = read_jsonl(args.edit_validation)
    verify_validation(edited_batch, edited)
    print(json.dumps(report(
        replies, candidates, decisions, validation, edits, edit_decisions, edited,
    ), ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
