"""Score predictions and recorded isolated runs without executing model replies."""

from base64 import b64decode
from difflib import SequenceMatcher
from math import comb
import re


CONDITIONS = ("baseline", "alternative")
TARGETS = ("native", "wasi")
OPEN_FENCE = re.compile(r"```(?:blasto)?[ \t]*\r?")
CLOSE_FENCE = re.compile(r"```[ \t]*\r?")


def program_source(text):
    """Remove one enclosing fence, preserving every byte inside its lines."""
    opening, separator, content = text.partition("\n")
    if separator and OPEN_FENCE.fullmatch(opening):
        body, end_of_body, closing = content.removesuffix("\n").rpartition("\n")
        if CLOSE_FENCE.fullmatch(closing):
            return body + end_of_body
    return text


def _lines(output):
    return output.removesuffix(b"\n").split(b"\n") if output else []


def output_errors(expected, actual):
    """Count excess LF-delimited lines and missing ASCII spaces on aligned lines.

    Only lines with identical non-space bytes can align. The space count is a
    lower bound when other content changes. Neither diagnostic affects a pass.
    """
    expected_lines = _lines(expected)
    actual_lines = _lines(actual)
    matcher = SequenceMatcher(
        None,
        [line.replace(b" ", b"") for line in expected_lines],
        [line.replace(b" ", b"") for line in actual_lines],
        autojunk=False,
    )
    missing_spaces = 0
    for before, after, size in matcher.get_matching_blocks():
        for offset in range(size):
            wanted = re.split(rb"[^ ]", expected_lines[before + offset])
            observed = re.split(rb"[^ ]", actual_lines[after + offset])
            missing_spaces += sum(
                max(0, len(left) - len(right))
                for left, right in zip(wanted, observed, strict=True)
            )
    return {
        "missing_spaces": missing_spaces,
        "extra_lines": max(0, len(actual_lines) - len(expected_lines)),
    }


def _usage(reply):
    usage = reply["usage"] if reply is not None else {}
    return {
        "attempted": reply is not None,
        "completed": reply is not None and reply["finish"] == "stop",
        "prompt_tokens": usage.get("prompt_tokens", 0),
        "completion_tokens": usage.get("completion_tokens", 0),
    }


def _diagnostic_totals(observations):
    return {
        "observed_outputs": len(observations),
        "missing_spaces": (
            sum(row["missing_spaces"] for row in observations) if observations else None
        ),
        "extra_lines": (
            sum(row["extra_lines"] for row in observations) if observations else None
        ),
    }


def score_reading(reply, expected):
    """The frozen answer omits the final print LF. A prediction may include it."""
    row = _usage(reply)
    answer = None if reply is None else reply["text"]
    row["success"] = row["completed"] and answer in (expected, expected + "\n")
    observations = []
    if answer is not None:
        if answer == expected or (answer and not answer.endswith("\n")):
            answer += "\n"
        observations.append(output_errors((expected + "\n").encode(), answer.encode()))
    row["output_errors"] = {"reading": _diagnostic_totals(observations)}
    return row


def repair_gate(text, damaged, reference, span, condition):
    """Check the whole-file reply against the frozen call span in damaged source."""
    from spelling import SpellingError, feature_spans

    start, end = span
    if not 0 <= start < end <= len(damaged):
        raise ValueError("invalid repair span")
    prefix, suffix = damaged[:start], damaged[end:]
    if not reference.startswith(prefix) or not reference.endswith(suffix):
        raise ValueError("reference changes protected source")
    candidate = program_source(text)
    valid_protection = (
        candidate.startswith(prefix)
        and candidate.endswith(suffix)
        and len(candidate) >= len(prefix) + len(suffix)
    )
    valid_call = False
    if valid_protection:
        call_span = (start, len(candidate) - len(suffix))
        try:
            valid_call = call_span in feature_spans(candidate, condition)
        except SpellingError:
            pass
    return {
        "protected_code": valid_protection,
        "valid_replacement": valid_call,
        "raw_exact": text == reference,
        "source_exact": candidate == reference,
    }


def _score_target(target, expected):
    built = target is not None and target["build"]["returncode"] == 0
    passed = [False] * len(expected)
    diagnostics = []
    if built:
        for i, (case, wanted) in enumerate(zip(target["cases"], expected, strict=True)):
            if case["returncode"] == 0:
                actual = b64decode(case["stdout_b64"], validate=True)
                passed[i] = actual == wanted
                diagnostics.append(output_errors(wanted, actual))
    return built, passed, _diagnostic_totals(diagnostics)


def score_program(
    reply, expected_outputs, execution, *, review_ok, structure_ok, repair=None
):
    """Score captured stdout after independent source review and sandbox execution."""
    row = _usage(reply)
    expected = [out.encode() for out in expected_outputs]
    if not expected or any(not out.endswith(b"\n") for out in expected):
        raise ValueError("expected exact runtime output including the final LF")
    target_rows = {
        target: _score_target(None if execution is None else execution[target], expected)
        for target in TARGETS
    }
    native, wasi = (target_rows[name] for name in TARGETS)
    compiled = native[0] and wasi[0]
    passed = sum(a and b for a, b in zip(native[1], wasi[1], strict=True))
    accepted_repair = repair is None or (
        repair["protected_code"] and repair["valid_replacement"]
    )
    row.update(
        compiled=compiled,
        cases=len(expected),
        passed_cases=passed,
        target_builds={name: result[0] for name, result in target_rows.items()},
        target_passed_cases={name: sum(result[1]) for name, result in target_rows.items()},
        target_case_disagreement=compiled and native[1] != wasi[1],
        output_errors={name: result[2] for name, result in target_rows.items()},
        review_ok=review_ok,
        structure_ok=structure_ok,
        success=(
            row["completed"]
            and review_ok
            and structure_ok
            and accepted_repair
            and compiled
            and passed == len(expected)
        ),
    )
    if repair is not None:
        row["repair"] = repair
    return row


def _sign_test(gains, losses):
    """Two-sided exact sign test conditional on the observed discordant pairs."""
    discordant = gains + losses
    return min(
        1.0,
        2 * sum(comb(discordant, k) for k in range(min(gains, losses) + 1))
        / 2**discordant,
    )


def _arm_totals(rows):
    reply_rows = [row for row in rows if row is not None]
    successes = sum(row["success"] for row in reply_rows)
    prompt = sum(row["prompt_tokens"] for row in reply_rows)
    completion = sum(row["completion_tokens"] for row in reply_rows)
    targets = sorted({target for row in reply_rows for target in row["output_errors"]})
    output = {}
    for target in targets:
        observed = [
            row["output_errors"][target]
            for row in reply_rows
            if target in row["output_errors"] and row["output_errors"][target]["observed_outputs"]
        ]
        output[target] = _diagnostic_totals(observed)
        output[target]["observed_outputs"] = sum(
            row["observed_outputs"] for row in observed
        )
    return {
        "planned": len(rows),
        "scored": len(reply_rows),
        "attempted": sum(row["attempted"] for row in reply_rows),
        "completed": sum(row["completed"] for row in reply_rows),
        "successes": successes,
        "compiled": sum(row.get("compiled", False) for row in reply_rows),
        "raw_exact_repairs": sum(
            row.get("repair", {}).get("raw_exact", False) for row in reply_rows
        ),
        "source_exact_repairs": sum(
            row.get("repair", {}).get("source_exact", False) for row in reply_rows
        ),
        "prompt_tokens": prompt,
        "completion_tokens": completion,
        "tokens_per_success": (prompt + completion) / successes if successes else None,
        "output_errors": output,
    }


def paired_summary(rows, plan_pairs):
    """Keep every frozen pair in its skill denominator, even if a reply is missing."""
    by_key = {}
    for row in rows:
        skill, task_id, condition = (row[key] for key in ("skill", "id", "condition"))
        key = (skill, task_id, condition)
        if condition not in CONDITIONS or task_id not in plan_pairs.get(skill, ()):
            raise ValueError(f"unplanned score row: {key}")
        if key in by_key:
            raise ValueError(f"duplicate score row: {key}")
        by_key[key] = row
    summary = {}
    for skill, ids in plan_pairs.items():
        if len(ids) != len(set(ids)):
            raise ValueError(f"duplicate frozen task ID in {skill}")
        arms = {
            condition: [by_key.get((skill, task_id, condition)) for task_id in ids]
            for condition in CONDITIONS
        }
        baseline, alternative = (
            {
                task_id
                for task_id, row in zip(ids, arms[condition], strict=True)
                if row is not None and row["success"]
            }
            for condition in CONDITIONS
        )
        gained, lost = sorted(alternative - baseline), sorted(baseline - alternative)
        observed_pairs = sum(
            a is not None and b is not None and a["attempted"] and b["attempted"]
            for a, b in zip(arms["baseline"], arms["alternative"], strict=True)
        )
        summary[skill] = {
            "pairs": len(ids),
            "attempted_pairs": observed_pairs,
            "both_pass": len(baseline & alternative),
            "neither_pass": len(ids) - len(baseline | alternative),
            "gained": gained,
            "lost": lost,
            "exact_sign_p": (
                _sign_test(len(gained), len(lost))
                if ids and observed_pairs == len(ids) else None
            ),
            "conditions": {
                condition: _arm_totals(arms[condition]) for condition in CONDITIONS
            },
        }
    return summary
