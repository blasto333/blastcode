"""Inspect and summarize experiment records without compiling or executing replies."""

from collections import Counter
from math import comb, sqrt
import re


_NAME = r"[A-Za-z_][A-Za-z0-9_]*"
_FUNCTION = rf"\b(?:fn|function)\s+{_NAME}(?:\.{_NAME})?"
_FENCE = re.compile(r"```([\w+-]*)[ \t]*\r?\n(.*?)\r?\n```", re.DOTALL)
_LITERALS_AND_COMMENTS = re.compile(
    r'''
    (?P<block_string>"""[\s\S]*?(?:"""|\Z))
    | (?P<string>"(?:\\[^\r\n]|[^"\\\r\n])*(?:"|(?=\r|\n|\Z)))
    | (?P<line_comment>//[^\r\n]*)
    | (?P<block_comment>/\*[\s\S]*?(?:\*/|\Z))
    | (?P<single_quote>'(?:\\[^\r\n]|[^'\\\r\n])*(?:'|(?=\r|\n|\Z)))
    | (?P<template>`(?:\\[\s\S]|[^`\\])*(?:`|\Z))
    ''',
    re.VERBOSE,
)
_JS_TYPES = r"(?:number|string|boolean|void|bigint|any|unknown|never|undefined)"
_JS_MARKERS = {
    "console_call": r"\bconsole\s*\.\s*(?:log|info|warn|error|debug|table)\s*\(",
    "declaration": rf"\b(?:const\s+{_NAME}\s*=|var\s+{_NAME}\s*[=;])",
    "arrow_function": rf"(?:\([^)]*\)|{_NAME})\s*=>",
    "strict_equality": r"===|!==",
    "nullish_operator": r"\?\?|\?\.",
    "for_of": rf"\bfor\s*\(?\s*(?:(?:const|let|var)\s+)?{_NAME}\s+of\s+",
    "c_style_for": r"\bfor\s*\([^;{}]*;[^;{}]*;",
    "js_global": r"\b(?:Array|JSON|Math|Object|Number|Reflect|String|Promise)\s*\.\s*\w+\s*\(",
    "js_conversion": r"\b(?:parseInt|parseFloat|isNaN)\s*\(",
    "js_host": r"\b(?:process|globalThis|window|document|Deno|Bun)\s*\.",
    "js_module": (
        r"\bmodule\s*\.\s*exports\b|\bexports\s*\.\s*\w+\s*="
        r"|\bimport\b\s*(?:[\{*]|\w+\s+from\b|\()"
        r"|\bexport\s+(?:default\b|(?:async\s+)?function\b|\{)"
    ),
    "ts_signature": (
        rf"{_FUNCTION}\s*\([^)]*(?:\b{_NAME}\s*:\s*{_JS_TYPES}\b)[^)]*\)"
        rf"|{_FUNCTION}\s*\([^)]*\)\s*(?::|->)\s*{_JS_TYPES}\b"
    ),
}
_JS_METHODS = re.compile(
    rf"\b({_NAME})\s*\.\s*"
    r"(toUpperCase|toLowerCase|replaceAll|charAt|charCodeAt|forEach|padStart|padEnd)\s*\("
)
_REVIEW_HOLDS = {
    "annotation": r"@",
    "shebang": r"\A\s*#!",
    "import_or_export": r"\b(?:import|export)\b\s*(?:\(|[\w{*])|\brequire\s*\(",
    "host_api": (
        r"\b(?:process|globalThis|window|document|Deno|Bun|std|fs|child_process)\s*(?:::|\.)"
        r"|\b(?:fetch|eval|dynamicImport|WebSocket)\s*\("
    ),
}
_SIGNATURE = re.compile(
    rf"{_FUNCTION}\s*\((?P<params>[^)]*)\)"
    rf"(?:\s*->\s*(?P<result>{_NAME}))?(?:\s*(?P<pure>!\s*pure\b))?"
)


def answer_source(text):
    """Extract a single full Markdown fence, leaving bare replies byte-for-byte."""
    fence = _FENCE.fullmatch(text.strip())
    return fence[2] if fence else text


def read_exact(actual, expected):
    """Treat one LF terminator as optional. Preserve all other bytes."""
    return actual.removesuffix("\n") == expected.removesuffix("\n")


def _outside_literals_and_comments(source):
    return _LITERALS_AND_COMMENTS.sub(
        lambda match: re.sub(r"[^\r\n]", " ", match[0]),
        source,
    )


def javascript_drift(text):
    """Record specific JS/TS forms outside strings and comments, for review."""
    fence = _FENCE.fullmatch(text.strip())
    source = answer_source(text)
    code = _outside_literals_and_comments(source)
    flags = [name for name, pattern in _JS_MARKERS.items() if re.search(pattern, code)]
    declared = set(re.findall(rf"\b(?:fn|function)\s+({_NAME}\.{_NAME})\s*\(", code))
    if any(f"{match[1]}.{match[2]}" not in declared for match in _JS_METHODS.finditer(code)):
        flags.append("js_method")
    if any(
        match.lastgroup == "template" and "${" in match[0]
        for match in _LITERALS_AND_COMMENTS.finditer(source)
    ):
        flags.append("template_literal")
    if fence and fence[1].lower() in {"js", "javascript", "mjs", "ts", "typescript"}:
        flags.append("js_fence")
    return sorted(flags)


def inspect_source(source):
    """Flag standalone benchmark inputs requiring a hold before compilation.

    Every source also needs independent manual inspection and offline sandboxing.
    These checks offer no isolation and cannot authorize compilation or execution.
    """
    code = _outside_literals_and_comments(source)
    flags = [name for name, pattern in _REVIEW_HOLDS.items() if re.search(pattern, code)]
    if not code.strip():
        flags.append("no_source_tokens")
    if "\x00" in source:
        flags.append("nul_byte")
    return sorted(flags)


def _signature_parts(signature):
    match = _SIGNATURE.fullmatch(signature)
    if not match:
        return None
    params = [param.strip() for param in match["params"].split(",") if param.strip()]
    if any(not re.fullmatch(rf"{_NAME}\s*:\s*{_NAME}", param) for param in params):
        return None
    return [param.split(":")[1].strip() for param in params], match["result"], bool(match["pure"])


def write_requirements(task, compiled_doc, affected_doc=None, *, manual_pass=None):
    """Check frozen structural requirements from trusted compiler documentation.

    Record manual confirmation of meaningful helper use or prescribed loop
    behavior separately. Reachability alone does not establish either.
    """
    functions = {entry["name"]: entry for entry in (compiled_doc or {}).get("functions", [])}
    main = functions.get("main", {})
    main_sig = _signature_parts(main.get("signature", ""))
    checks = {"params_match": bool(main_sig and main_sig[0] == task["params"])}
    if helper := task.get("helper"):
        reference = _outside_literals_and_comments(task["source"])
        expected_match = re.search(
            rf"\bfn\s+{re.escape(helper)}\s*\([^)]*\)\s*->\s*{_NAME}\s*!\s*pure\b",
            reference,
        )
        expected = _signature_parts(expected_match[0]) if expected_match else None
        if not expected:
            raise ValueError(f"Missing frozen signature for helper {helper!r}")
        actual = functions.get(helper, {})
        checks["helper_signature_match"] = (
            _signature_parts(actual.get("signature", "")) == expected and actual.get("pure") is True
        )
        checks["helper_directly_called"] = "main" in (affected_doc or {}).get("direct_callers", [])
    if task.get("helper") or task.get("loop"):
        checks["behavior_review_pass"] = manual_pass is True
    return dict(checks, passed=all(checks.values()))


def _wilson95(successes, total):
    if not total:
        return None
    z = 1.959963984540054
    p = successes / total
    denominator = 1 + z * z / total
    center = (p + z * z / (2 * total)) / denominator
    radius = z * sqrt((p * (1 - p) + z * z / (4 * total)) / total) / denominator
    return [max(0.0, center - radius), min(1.0, center + radius)]


def _paired_metric(pairs, field, baseline, alternative):
    statuses = Counter()
    gains, losses, unknown = [], [], []
    for task_id, answers in sorted(pairs.items()):
        before = answers.get(baseline, {}).get(field)
        after = answers.get(alternative, {}).get(field)
        if before is None or after is None:
            unknown.append(task_id)
            continue
        if field == "javascript_drift":
            before, after = bool(before), bool(after)
        if not isinstance(before, bool) or not isinstance(after, bool):
            raise ValueError(f"Expected boolean {field!r} for {task_id!r}")
        statuses[before, after] += 1
        if after and not before:
            gains.append(task_id)
        if before and not after:
            losses.append(task_id)
    discordant = len(gains) + len(losses)
    observed = sum(statuses.values())
    exact_p = None
    if observed:
        tail = sum(comb(discordant, k) for k in range(min(len(gains), len(losses)) + 1))
        exact_p = min(1.0, 2 * tail / 2**discordant)
    return {
        "paired_observed": observed,
        "both_true": statuses[True, True],
        "both_false": statuses[False, False],
        "alternative_only": gains,
        "baseline_only": losses,
        "alternative_true": statuses[True, True] + len(gains),
        "baseline_true": statuses[True, True] + len(losses),
        "unobserved": unknown,
        "exact_two_sided_mcnemar_p": exact_p,
    }


def _condition_summary(answers):
    outcomes = [row["passed"] for row in answers if row.get("passed") is not None]
    successes = sum(outcomes)
    counts = {
        field: sum(row[field] for row in answers if row.get(field) is not None)
        for field in ("prompt_tokens", "completion_tokens")
    }
    token_complete = all(
        row.get("prompt_tokens") is not None and row.get("completion_tokens") is not None
        for row in answers
    )
    javascript = Counter()
    for row in answers:
        if isinstance(categories := row.get("javascript_drift"), list):
            javascript.update(categories)
    return {
        "records": len(answers),
        "observed": len(outcomes),
        "passed": successes,
        "pass_fraction_wilson_95": _wilson95(successes, len(outcomes)),
        "tokens": counts,
        "tokens_per_success": sum(counts.values()) / successes if successes and token_complete else None,
        "replies_with_javascript_drift": sum(bool(row.get("javascript_drift")) for row in answers),
        "javascript_categories": dict(sorted(javascript.items())),
    }


def paired_summary(rows, baseline="fn", alternative="function"):
    """Summarize blinded decisions paired by skill and ID.

    Record failed and unfinished attempts as false. Null denotes unobserved
    evidence and appears in missing pairs instead of becoming an imputed score.
    """
    if baseline == alternative:
        raise ValueError("The two conditions must be distinct")
    skills = {}
    for row in rows:
        condition = row["condition"]
        if condition not in (baseline, alternative):
            raise ValueError(f"Unknown condition {condition!r}")
        pair = skills.setdefault(row["skill"], {}).setdefault(row["id"], {})
        if condition in pair:
            raise ValueError(f"Duplicate observation for {row['skill']}/{row['id']}/{condition}")
        pair[condition] = row

    summary = {}
    for skill, pairs in sorted(skills.items()):
        answers = [row for pair in pairs.values() for row in pair.values()]
        metrics = ("passed", "compiled", "compiler_only_passed", "exact_restoration", "javascript_drift")
        summary[skill] = {
            "distinct_cases": len(pairs),
            "conditions": {
                condition: _condition_summary([row for row in answers if row["condition"] == condition])
                for condition in (baseline, alternative)
            },
            "paired": {
                field: _paired_metric(pairs, field, baseline, alternative)
                for field in metrics
                if field == "passed" or any(field in row for row in answers)
            },
        }
    return summary
