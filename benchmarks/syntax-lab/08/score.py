"""Score one frozen answer. Only reviewed code can reach the offline runner."""

import re

import conditions
import isolate


def source(text):
    """Allow the same single outer presentation fence as open-model/score.py."""
    fence = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.DOTALL)
    return fence[1] if fence else text


def apply_edits(code, edits):
    """Apply one suggestion pass to a copy using the original UTF-8 offsets."""
    data, pos, out = code.encode(), 0, bytearray()
    for edit in edits:
        start, end = edit["start"], edit["end"]
        if not pos <= start < end <= len(data):
            raise ValueError("invalid compiler edit")
        out.extend(data[pos:start])
        out.extend(edit["replace"].encode())
        pos = end
    out.extend(data[pos:])
    return out.decode()


def requirements(task, code, functions):
    # The selected references use canonical signatures, as in doc --json.
    signatures = {f["name"]: f["signature"] for f in functions}
    helper = task.get("helper")
    for name in ["main"] + ([helper] if helper else []):
        expected = re.search(rf"\bfn {name}\([^{{]+", task["source"])[0].strip()
        actual = signatures.get(name, "")
        if name == helper and "pure helper" not in task["task"]:
            expected, actual = (s.removesuffix(" !pure") for s in (expected, actual))
        if actual != expected:
            return "signature"

    # Only count calls in main. Strings, comments, declarations and inline
    # tests cannot stand in for use. Also inspect the actual logic by hand.
    tokens, closes = conditions.tokenize(code)
    words = [token[0] for token in tokens]
    start = words.index("{", words.index("main"))
    body = words[start + 1:closes[start]]
    if helper and not any(body[i:i + 2] == [helper, "("] and (i == 0 or body[i - 1] != ".")
                          for i in range(len(body))):
        return "helper"
    # Loops can also be in helpers. Exclude file-level "test for" ranges.
    if task.get("loop") and not any(prev in {"{", "}", ";"} and word in {"for", "while"}
                                    for prev, word in zip(words, words[1:])):
        return "loop"
    return None


def reject(reason):
    return dict(compiled=False, passed=0, success=False, error=reason)


def evaluate(task, arm, code, *, reviewed=False):
    if not reviewed:
        raise ValueError("inspect this source first")
    try:
        if not conditions.spans(code, arm):
            return reject("missing if")
    except ValueError:
        return reject("spelling gate")
    run = isolate.evaluate(code, task["cases"])
    if not run["compiled"]:
        return reject(run.get("error", "build"))

    mismatch = run["native"] != run["wasi"]
    error = requirements(task, code, run["functions"])
    if not run["inline_tests"]:
        error = "inline tests"
    if run["passed"] != len(task["cases"]) or mismatch:
        error = "output"
    result = dict(compiled=True, target_mismatch=mismatch, passed=run["passed"], success=not error)
    if error:
        result["error"] = error
    return result


def header_only(text):
    # A comment could swallow protected text. Reject even balanced extra blocks.
    try:
        tokens, _ = conditions.tokenize(text)
    except ValueError:
        return False
    return (len(tokens) >= 2 and tokens[0][0] == "if" and "//" not in text
            and not any(t[0] in {"if", "{", "}", ";", "=", "else", "let", "try"}
                        for t in tokens[1:]))


def score(task, skill, arm, reply, *, reviewed=False):
    text, finished = reply["text"], reply["finish"] == "stop"
    if skill == "read":
        expected = task["expected"]
        return {"success": finished and text in (expected, expected + "\n")}
    if skill == "repair":
        from study import damage

        prefix, header, suffix = damage(task, arm)
        answer = text.strip()
        if not finished or not header_only(answer):
            return dict(reject("unsafe header" if finished else "unfinished"), exact=False)
        result = evaluate(task, arm, prefix + answer + suffix, reviewed=reviewed)
        return dict(result, exact=answer == header)
    if skill != "write":
        raise ValueError("unknown skill")
    if not finished:
        return reject("unfinished")
    code = source(text)
    result = evaluate(task, arm, code, reviewed=reviewed)
    if not result["compiled"] and result["error"] not in ("missing if", "spelling gate"):
        edits = isolate.suggest(code)
        if edits:
            result["edits"] = edits
    return result
