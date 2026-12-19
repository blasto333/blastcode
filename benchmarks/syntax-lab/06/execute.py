"""Score one reviewed, lowered copy. The caller checks the study arm and task structure."""
import json
import re
from subprocess import TimeoutExpired

from isolate import Sandbox


# Blasto reports the first error. Keep undeclared names and immutable bindings separate.
TYPE_ERROR = re.compile(
    r"error\[E(?:0277|0282|0283|0284|0308|0368|0369|0600|0605|0606|0610|0618|0631|0689)\]:"
    r"|unsupported type |give the parts a list type,|give the list a type,"
)
TARGETS = {
    "native": ((), "program", ("./program",)),
    "wasi": (("--target", "wasm32-wasip1"), "program.wasm",
             ("node", "--no-warnings", "wasi.mjs", "program.wasm")),
}


def _report(box, command, *flags):
    proc = box.run("blasto", command, "main.blasto", "--json", *flags)
    data = json.loads(proc.stdout)
    if data["ok"] != (proc.returncode == 0) or data.get("code") in {"toolchain", "io"}:
        raise RuntimeError(f"{command} failed: {data}")
    return data


def suggest(source):
    """Return a proposed copy for review. Apply one pass of UTF-8 byte ranges."""
    with Sandbox(source) as box:
        report = _report(box, "check", "--suggest")
    if report["ok"] or not report.get("edits"):
        return None
    original = source.encode()
    offset = 0
    result = bytearray()
    for edit in report["edits"]:
        start, end = edit["start"], edit["end"]
        if not offset <= start < end <= len(original):
            raise ValueError("Invalid or overlapping compiler edits")
        result.extend(original[offset:start])
        result.extend(edit["replace"].encode())
        offset = end
    result.extend(original[offset:])
    return result.decode()


def _target(box, name, cases, diagnostics):
    flags, dest, program = TARGETS[name]
    outcome = {"compiled": False, "cases": [False] * len(cases), "inline_tests": False}
    try:
        build = box.run("blasto", "build", "main.blasto", *flags, "-o", dest)
        if build.returncode:
            diagnostics.append({"code": "build", "target": name,
                                "message": build.stderr[:1024].decode(errors="replace")})
            return outcome
        outcome["compiled"] = True
        tests = _report(box, "test", *flags)
        outcome["inline_tests"] = tests["ok"] or tests.get("code") == "no_tests"
        if not outcome["inline_tests"]:
            diagnostics.append({"code": "tests", "target": name, "message": tests})
    except TimeoutExpired:
        diagnostics.append({"code": "timeout", "target": name, "message": "build or test"})
        if not outcome["compiled"]:
            return outcome

    for index, (args, expected) in enumerate(cases):
        try:
            proc = box.run(*program, *args)
        except TimeoutExpired:
            diagnostics.append({"code": "timeout", "target": name, "case": index})
            continue
        ok = proc.returncode == 0 and not proc.stderr and proc.stdout == (expected + "\n").encode()
        outcome["cases"][index] = ok
        if not ok:
            diagnostics.append({"code": "runtime" if proc.returncode else "output",
                                "target": name, "case": index, "exit": proc.returncode,
                                "stdout": proc.stdout[:256].decode(errors="replace"),
                                "stderr": proc.stderr[:256].decode(errors="replace")})
    return outcome


def evaluate(source, cases, params):
    """Count each input once, requiring exact output and a clean exit on both targets."""
    if not cases:
        raise ValueError("No saved inputs")
    diagnostics = []
    result = dict(compiled=False, passed=0, success=False, type_error=False,
                  diagnostics=diagnostics, params_match=False, inline_tests=False, targets={})
    with Sandbox(source) as box:
        try:
            check = _report(box, "check")
            if not check["ok"]:
                diagnostics.append({k: check[k] for k in ("code", "line", "message")})
                result["type_error"] = bool(TYPE_ERROR.match(check["message"]))
                return result
            docs = _report(box, "doc")
        except TimeoutExpired:
            diagnostics.append({"code": "timeout", "message": "check or doc"})
            return result
        main = next(f for f in docs["functions"] if f["name"] == "main")
        fields = main["signature"].split("(", 1)[1].split(")", 1)[0]
        types = [p.split(":")[-1].strip() for p in fields.split(",") if p.strip()]
        result["params_match"] = types == params and "@stdin" not in fields
        if not result["params_match"]:
            diagnostics.append({"code": "signature", "message": main["signature"]})
        result["targets"] = {name: _target(box, name, cases, diagnostics) for name in TARGETS}
    targets = result["targets"].values()
    result["compiled"] = all(t["compiled"] for t in targets)
    result["inline_tests"] = all(t["inline_tests"] for t in targets)
    result["passed"] = sum(all(pair) for pair in zip(*(t["cases"] for t in targets), strict=True))
    result["success"] = (result["compiled"] and result["inline_tests"]
                         and result["params_match"] and result["passed"] == len(cases))
    return result
