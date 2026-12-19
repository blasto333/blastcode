"""Scoring rules for the paired text-call experiment. This module executes no replies."""

from collections import Counter, defaultdict
from math import comb
import re


CONDITIONS = ("namespace", "receiver")
IDENTIFIER = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")


def exact_reading(text, expected):
    """The expected text omits only the final line terminator from stdout."""
    return text == expected or text == expected + "\n"


def program_source(text):
    """Remove one outer Markdown fence, preserving any whitespace in the code."""
    fence = re.fullmatch(r"```[A-Za-z0-9_+-]*[ \t]*\n(.*)\n```", text.strip(), re.DOTALL)
    return fence[1] if fence else text


def repair_source(text, damaged, clean, protected_range):
    """Require one operation-name replacement and return code and exact restoration."""
    start, end = protected_range
    if not (0 <= start < end <= len(damaged)) or not IDENTIFIER.fullmatch(damaged[start:end]):
        raise ValueError("Invalid frozen operation-name span")

    prefix = damaged[:start]
    suffix = damaged[end:]

    def operation(source):
        if len(source) < len(prefix) + len(suffix):
            raise ValueError("Reply changed protected code")
        if not source.startswith(prefix) or not source.endswith(suffix):
            raise ValueError("Reply changed protected code")
        replacement = source[start:len(source) - len(suffix)]
        if not IDENTIFIER.fullmatch(replacement):
            raise ValueError("The repair must replace exactly one operation name")
        return replacement

    expected = operation(clean)
    source = program_source(text)
    # A transport newline after the whole program is optional, including after a fence.
    if damaged.endswith("\n") and not source.endswith("\n"):
        source += "\n"
    elif not damaged.endswith("\n") and source.endswith("\n"):
        source = source[:-1]
    return source, operation(source) == expected


def verify_signatures(doc_json, required, helper_signatures):
    """Check positional types and unique full helper signatures emitted by Blasto."""
    functions = defaultdict(list)
    for function in doc_json["functions"]:
        functions[function["name"]].append(function["signature"])
    for name, signature in helper_signatures.items():
        if functions[name] != [signature]:
            return False
    for name, required_types in required.items():
        if len(functions[name]) != 1:
            return False
        signature = functions[name][0]
        match = re.fullmatch(rf"fn {re.escape(name)}\(([^()]*)\)(?: .+)?", signature)
        if match is None:
            return False
        parameters = match[1].split(",") if match[1] else []
        if any(":" not in param or param.lstrip().startswith("@") for param in parameters):
            return False
        if [param.split(":", 1)[1].strip() for param in parameters] != required_types:
            return False
    return True


def _condition_summary(rows, denominator):
    correct = sum(row["correct"] for row in rows)
    summary = {"total": denominator, "recorded": len(rows), "correct": correct}
    for key in ("built", "exact_restoration"):
        values = [row[key] for row in rows if row.get(key) is not None]
        summary[key] = sum(values) if values else None
        summary[f"{key}_recorded"] = len(values)
    for key in ("prompt_tokens", "completion_tokens"):
        values = [row[key] for row in rows if row.get(key) is not None]
        summary[key] = sum(values) if values else None
        summary[f"{key}_recorded"] = len(values)
    full_usage = all(summary[f"{key}_recorded"] == denominator
                     for key in ("prompt_tokens", "completion_tokens"))
    summary["tokens_per_success"] = (
        round((summary["prompt_tokens"] + summary["completion_tokens"]) / correct, 2)
        if full_usage and correct else None
    )
    return summary


def _paired_outcomes(namespace, receiver):
    if namespace and receiver:
        return "both_correct"
    if receiver:
        return "receiver_gain"
    if namespace:
        return "receiver_regression"
    return "neither_correct"


def _sign_test(gains, regressions):
    discordant = gains + regressions
    if not discordant:
        return 1.0
    return min(1.0, 2 * sum(comb(discordant, k) for k in range(min(gains, regressions) + 1))
               / (2 ** discordant))


def paired_summary(rows, expected):
    """Summarize once against frozen skill/ID lists, retaining missing requests."""
    indexed = {}
    for row in rows:
        skill, case_id, condition = (row[key] for key in ("skill", "id", "condition"))
        key = (skill, case_id, condition)
        if case_id not in expected.get(skill, []) or condition not in CONDITIONS or key in indexed:
            raise ValueError(f"Unexpected or duplicate outcome {key!r}")
        indexed[key] = row

    summary = {}
    for skill, case_ids in expected.items():
        if len(case_ids) != len(set(case_ids)):
            raise ValueError(f"Duplicate frozen IDs in {skill}")
        condition_rows = defaultdict(list)
        paired_ids = defaultdict(list)
        families = defaultdict(Counter)
        for case_id in case_ids:
            pair = [indexed.get((skill, case_id, condition)) for condition in CONDITIONS]
            for condition, row in zip(CONDITIONS, pair):
                if row is not None:
                    condition_rows[condition].append(row)
            case_families = {row["family"] for row in pair if row is not None}
            if len(case_families) > 1:
                raise ValueError(f"Inconsistent family for {skill}/{case_id}")
            outcome = (_paired_outcomes(pair[0]["correct"], pair[1]["correct"])
                       if all(row is not None for row in pair) else "missing_pair")
            paired_ids[outcome].append(case_id)
            if case_families:
                families[case_families.pop()][outcome] += 1
        paired = {
            key: {"count": len(paired_ids[key]), "ids": paired_ids[key]}
            for key in ("both_correct", "receiver_gain", "receiver_regression",
                        "neither_correct", "missing_pair")
        }
        summary[skill] = {
            "conditions": {condition: _condition_summary(condition_rows[condition], len(case_ids))
                           for condition in CONDITIONS},
            "paired": paired,
            "family_count": len(families),
            "families": {family: dict(counts) for family, counts in sorted(families.items())},
            # This descriptive test assumes independent cases, which related families may violate.
            "case_sign_test_p": (_sign_test(paired["receiver_gain"]["count"],
                                             paired["receiver_regression"]["count"])
                                 if case_ids and not paired_ids["missing_pair"] else None),
        }
    return summary
