"""Score frozen tasks. Keep model replies and compiler proposals separate."""

import hashlib
import json
import re
import subprocess


def reading(task, reply):
    want = task["expected"]
    return {"success": reply["finish"] == "stop" and reply["text"] in (want, want + "\n")}


def _cases(task):
    if "cases" in task:
        if not task["cases"]:
            raise ValueError("No saved cases")
        return task["cases"]
    return [[task["args"], task["expected"]]]


def _report(task):
    return {"success": False, "compiled": False, "passed": 0, "cases": len(_cases(task))}


def _review(text, review):
    if review["sha256"] != hashlib.sha256(text.encode()).hexdigest():
        raise ValueError("Review does not match this answer")
    if type(review["safe"]) is not bool or type(review["structure"]) is not bool:
        raise ValueError("Expected explicit safety and structure decisions")
    return review["safe"]


def _edits(code, edits):
    """check --suggest returns UTF-8 byte ranges for the unchanged source."""
    data = code.encode()
    copy = bytearray()
    offset = 0
    for edit in edits:
        start, end = edit["start"], edit["end"]
        if not offset <= start < end <= len(data):
            raise ValueError("Invalid compiler edit")
        copy.extend(data[offset:start])
        copy.extend(edit["replace"].encode())
        offset = end
    copy.extend(data[offset:])
    return copy.decode()


def writing(cli, task, reply, review):
    """The review covers loop behavior, lists, helper signatures and actual use."""
    if "params" not in task:
        raise ValueError("Missing writing signature")
    if reply["finish"] != "stop":
        return dict(_report(task), error="unfinished")
    text = reply["text"]
    if not _review(text, review):
        return dict(_report(task), error="unsafe")
    # Match open-model/score.py. Never modify the text inside a fence.
    fence = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.DOTALL)
    return _evaluate(cli, task, fence[1] if fence else text, review["structure"], suggest=True)


def corrected(cli, task, suggestion, review):
    """Use only a separately inspected compiler copy. No second suggestion."""
    if "params" not in task:
        raise ValueError("Missing writing signature")
    if not _review(suggestion, review):
        return dict(_report(task), error="unsafe")
    return _evaluate(cli, task, suggestion, review["structure"])


# These are the tokens needed by the frozen scalar declarations, including
# len(books), rooms * 3 and "Lobby". Preserve whitespace inside string literals.
TOKEN = re.compile(r'"(?:[^"\\\r\n]|\\.)*"|[a-zA-Z_][a-zA-Z_0-9]*|[0-9]+|[();=*]')


def _tokens(line):
    if TOKEN.sub("", line).strip(" \t"):
        return None
    return TOKEN.findall(line)


def restore(task, reply):
    """Return the proposed source on a copy, or None for any extra change."""
    lines = task["source"].split("\n")
    i = task["line"] - 1
    if not 0 <= i < len(lines):
        raise ValueError("Invalid damaged line")
    declaration = re.fullmatch(r"([ \t]*)(?:let mut|var) (.+;)", lines[i])
    tokens = _tokens(lines[i])
    if not declaration or not tokens:
        raise ValueError("Unsupported damaged declaration")
    indent, tail = declaration.groups()
    lines[i] = indent + "let " + tail
    if "\n".join(lines) != task["broken"]:
        raise ValueError("The fixture differs outside the permitted damage")
    line = reply["text"].removesuffix("\n")
    if reply["finish"] != "stop" or _tokens(line) != tokens:
        return None
    lines[i] = indent + line
    return "\n".join(lines)


def repair(cli, task, reply, review):
    proposal = restore(task, reply)
    text = reply["text"]
    original = task["source"].split("\n")[task["line"] - 1].strip()
    row = {"protected": proposal is not None,
           "exact": proposal is not None and text.removesuffix("\n") == original}
    if proposal is None:
        error = "scope" if reply["finish"] == "stop" else "unfinished"
        return dict(_report(task), error=error, **row)
    if not _review(text, review):
        return dict(_report(task), error="unsafe", **row)
    return dict(_evaluate(cli, task, proposal, review["structure"]), **row)


def reference(cli, task):
    """Trusted, frozen exercise source only."""
    return _evaluate(cli, task, task["source"], True)


def _signature(run, task, row):
    docs = run("blasto", "doc", "main.blasto", "--json")
    if docs.returncode:
        raise RuntimeError("Cannot read signatures for a checked program")
    functions = {f["name"]: f["signature"] for f in json.loads(docs.stdout)["functions"]}
    row["main"] = functions["main"]
    params = row["main"].split("(", 1)[1].split(")", 1)[0]
    types = [p.split(":")[-1].strip() for p in params.split(",") if p.strip()]
    row["params_match"] = types == task["params"] and "@stdin" not in params
    if task.get("helper"):
        name = task["helper"]
        row["helper"] = functions.get(name)
        row["helper_called"] = False
        if name in functions:
            calls = run("blasto", "doc", "main.blasto", "--affected", name, "--json")
            if calls.returncode:
                raise RuntimeError("Cannot check helper use")
            row["helper_called"] = "main" in json.loads(calls.stdout)["direct_callers"]


def _evaluate(cli, task, code, structure, suggest=False):
    from isolate import sandbox

    row = dict(_report(task), structure=structure)
    try:
        with sandbox(cli, code) as execute:
            def run(*cmd):
                result = execute(*cmd)
                if result.returncode == 124:
                    raise subprocess.TimeoutExpired(cmd, None)
                return result

            check = run("blasto", "check", "main.blasto", "--json", *(["--suggest"] if suggest else []))
            info = json.loads(check.stdout)
            if check.returncode or not info["ok"]:
                row["error"] = info["code"]
                if suggest and info.get("edits"):
                    row["edits"] = info["edits"]
                    row["suggestion"] = _edits(code, info["edits"])
                return row
            if "params" in task:
                _signature(run, task, row)
            _targets(run, task, row)
    except subprocess.TimeoutExpired:
        row["error"] = "timeout"
        return row

    for ok, reason in (
        (row["compiled"], "build"),
        (row["passed"] == row["cases"], "output"),
        (row.get("params_match", True), "params"),
        (row.get("helper_called", True), "helper"),
        (row["inline_tests"], "inline_tests"),
        (structure, "structure"),
    ):
        if not ok:
            row["error"] = reason
            return row
    row["success"] = True
    return row


def _targets(run, task, row):
    targets = (
        ("native", [], "program", ["./program"]),
        ("wasi", ["--target", "wasm32-wasip1"], "program.wasm",
         ["node", "--no-warnings", "/wasi.mjs", "program.wasm"]),
    )
    for name, flags, path, _ in targets:
        build = run("blasto", "build", "main.blasto", *flags, "-o", path)
        row[name + "_build"] = build.returncode == 0
    row["compiled"] = row["native_build"] and row["wasi_build"]
    row["inline_tests"] = True
    for name, flags, _, runner in targets:
        if not row[name + "_build"]:
            continue
        test = run("blasto", "test", "main.blasto", "--json", *flags)
        report = json.loads(test.stdout)
        if report.get("code") != "no_tests":
            row["inline_tests"] &= test.returncode == 0 and report["ok"]
        row[name] = []
        for args, expected in _cases(task):
            result = run(*runner, *args)
            row[name].append(result.returncode == 0 and result.stdout == (expected + "\n").encode())
    if row["compiled"]:
        row["disagreement"] = row["native"] != row["wasi"]
        row["passed"] = sum(a and b for a, b in zip(row["native"], row["wasi"]))
