"""Score a reviewed copy against the saved inputs. Never contact a model."""

import json
from pathlib import Path
import re
from subprocess import TimeoutExpired
import tempfile

import isolation
import spellings


ROOT = Path(__file__).resolve().parents[3]
CLI = ROOT / "target/release/blasto"
WASI = ROOT / "tests/wasi.mjs"
TARGETS = {"native": (), "wasi": ("--target", "wasm32-wasip1")}


def unfence(text):
    """Match open-model/score.py on a single Markdown wrapper."""
    fence = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.DOTALL)
    return fence[1] if fence else text


def _suggestion(code, edits, arm):
    # The compiler sees short syntax. Its offsets count UTF-8 bytes there.
    data = code.encode()
    result = bytearray()
    cursor = 0
    for edit in edits:
        start, end = edit["start"], edit["end"]
        if not cursor <= start < end <= len(data):
            raise ValueError("invalid compiler edit")
        result.extend(data[cursor:start])
        result.extend(edit["replace"].encode())
        cursor = end
    result.extend(data[cursor:])
    return spellings.translate(result.decode(), "short", arm)


def _types(signature):
    args, result = signature.split("(", 1)[1].split(")", 1)
    params = [p.split(":")[-1].strip() for p in args.split(",") if p.strip()]
    return params, result.strip().removesuffix(" !pure")


def _signatures(task, command, report):
    docs = command("doc")
    if not docs["ok"]:
        report["error"] = "doc"
        return
    signatures = {f["name"]: f["signature"] for f in docs["functions"]}
    report["signatures"] = signatures
    main = signatures["main"]
    report["params_match"] = "@stdin" not in main and _types(main)[0] == task["params"]
    helper = task.get("helper")
    if helper:
        # The selected references use single-line helper declarations. Check
        # optional purity only when specified in the request. Source review
        # must still confirm the call actually contributes to the answer.
        expected = next(line for line in task["source"].splitlines()
                        if line.startswith(f"fn {helper}(")).split("{")[0]
        actual = signatures.get(helper)
        report["helper_match"] = bool(
            actual and _types(actual) == _types(expected)
            and (not re.search(r"\bpure\b", task["task"]) or actual.endswith(" !pure"))
        )
        if actual:
            affected = command("doc", "--affected", helper)
            report["helper_reachable"] = affected["ok"] and any(
                caller["name"] == "main" for caller in affected["callers"]
            )


def _run_cases(work, cases, report):
    outcomes = {}
    for target in TARGETS:
        program = [work / "program"] if target == "native" else [
            "node", "--no-warnings", WASI, work / "program.wasm"
        ]
        outcomes[target] = []
        for args, expected in cases:
            try:
                run = isolation.run(work, *program, *args)
                passed = (run.returncode == 0 and not run.stderr
                          and run.stdout == (expected + "\n").encode())
            except TimeoutExpired:
                report["error"] = "timeout"
                passed = False
            outcomes[target].append(passed)
    report["passed"] = sum(all(pair) for pair in zip(*outcomes.values()))
    report["case_status_disagreement"] = outcomes["native"] != outcomes["wasi"]
    if report["passed"] != len(cases):
        report["outcomes"] = outcomes


def score(task, source, arm, *, reviewed, suggest=False, requirements_ok=None, cli=CLI):
    """Require explicit safety review and separate helper/loop review where needed.

    A suggestion is returned as unexecuted source for a new review. Pass the
    reviewed copy to score with suggest=False for the compiler-only result.
    """
    if reviewed is not True:
        raise ValueError("review required before compilation")
    cases = task["cases"] if "cases" in task else [(task["args"], task["expected"])]
    if not cases:
        raise ValueError("no saved cases")
    report = dict(compiled=False, complete=False, passed=0, cases=len(cases))
    if task.get("helper") or task.get("loop"):
        report["requirements_ok"] = requirements_ok is True
    try:
        code = spellings.lower(source, arm)
    except ValueError:
        return dict(report, error="spelling")

    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        path = work / "main.blasto"
        path.write_bytes(code.encode())

        def command(verb, *flags):
            result = isolation.run(work, cli, verb, path, *flags, "--json")
            info = json.loads(result.stdout)
            if info["ok"] != (result.returncode == 0):
                raise RuntimeError(f"inconsistent status from blasto {verb}")
            return info

        try:
            check = command("check", "--suggest") if suggest else command("check")
            if not check["ok"]:
                report["error"] = check["code"]
                if suggest and check.get("edits"):
                    report["suggestion"] = _suggestion(code, check["edits"], arm)
                return report
            for target, flags in TARGETS.items():
                dest = work / ("program" if target == "native" else "program.wasm")
                if isolation.run(work, cli, "build", path, *flags, "-o", dest).returncode:
                    return dict(report, error=f"build_{target}")
            report["compiled"] = True
            _run_cases(work, cases, report)
            if "params" in task:
                _signatures(task, command, report)
            native = command("test")
            if native.get("code") != "no_tests":
                wasm = command("test", *TARGETS["wasi"])
                report["inline_tests"] = native["ok"] and wasm["ok"]
        except TimeoutExpired:
            return dict(report, error="timeout")
    for key in ("params_match", "helper_match", "helper_reachable", "requirements_ok", "inline_tests"):
        if report.get(key) is False:
            report.setdefault("error", key)
    if report["passed"] != report["cases"]:
        report.setdefault("error", "outputs")
    report["complete"] = "error" not in report
    return report
