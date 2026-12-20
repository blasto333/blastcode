"""Score reviewed project answers. Only the supplied offline replay sandbox runs Blasto."""
import json
from pathlib import Path
import re
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE.parent / "compact"))
import replay
from score import source

# The replay helper adds its own directory to the front of the import path.
sys.path.insert(0, str(HERE))
import context
import more_cases
import more_repairs

SIZES = {"small": 1, "medium": 4, "large": 12}


def _task(size, skill, seed=0):
    if size not in SIZES or skill not in ("read", "build", "repair"):
        raise ValueError("Unknown project task")
    folder = "build" if skill == "build" else "fixtures"
    task = json.loads((HERE / folder / f"{size}.json").read_bytes())
    if skill == "build":
        task["cases"].extend(more_cases.build(size))
    elif skill == "repair":
        task["cases"].extend(more_repairs.repair(size))
    if seed and skill in ("build", "repair"):
        generator = more_cases if skill == "build" else more_repairs
        task["cases"].extend(generator.sample(size, seed))
    return task


def _helper(original, task):
    # The trusted targets have one return statement. Replace only its expression.
    name = re.escape(task["function"])
    pattern = (rf"^function {name}\((?P<params>[^()\n]*)\): \w+ \{{\n"
               r"    return (?P<expression>[^;{}\n]+);\n\}$")
    matches = list(re.finditer(pattern, original, re.MULTILINE))
    if len(matches) != 1:
        raise ValueError("Expected exactly one repair target")
    return matches[0]


def _repair(original, task, replacement):
    match = _helper(original, task)
    # Apply the byte cap before discarding whitespace around the answer.
    if len(original.encode()) - len(match[0].encode()) + len(replacement.encode()) > 8192:
        return None
    header = match[0].partition("{")[0]
    proposed, _, rest = replacement.strip().partition("{")
    if re.findall(r"\w+|\S", proposed) != re.findall(r"\w+|\S", header):
        return None
    body = re.fullmatch(r"\s*return\b[ \t]*([^;{}]+);\s*\}", rest)
    if not body:
        return None
    expression = body[1].strip()
    # Accept just the inputs, whole numbers, plain messages, comparisons,
    # arithmetic and conditional expressions. The compiler checks types and syntax.
    names = {arg.split(":")[0].strip() for arg in match["params"].split(",")}
    clean = re.sub(r"""(["'])[A-Za-z ]*\1""", "0", expression)
    if (not re.fullmatch(r"(?:[a-zA-Z_0-9 \t\r\n()?:+*/%\-]|===|!==|<=|>=|&&|\|\||[<>!])+", clean)
            or any(marker in expression for marker in ("//", "/*", "*/", '"""', "++", "--"))
            or set(re.findall(r"[a-zA-Z_]\w*", clean)) - names):
        return None
    return original[:match.start("expression")] + expression + original[match.end("expression"):]


def _passes(run, task):
    return (all(run[k] for k in ("compiled", "params", "names", "tests"))
            and not run["disagreement"] and run["passed"] == len(task["cases"]))


def _verify(command, task, code):
    if not command:
        raise ValueError("Expected a prepared sandbox command")
    run, _ = replay.run(command, task, code, "measure")
    return run


def score(size, skill, selection, answer, finish, command, *, output_only=False, seed=0, direct=False):
    task = _task(size, skill, seed)
    located = None if skill == "build" or direct else selection.strip() == task["entry"]
    result = dict(located=located, compiled=None, correct=False, verify_ms=0,
                  native_ms=None, wasi_ms=None)
    if finish != "stop" or located is False:
        return result
    if skill == "read":
        expected = ("" if output_only else task["function"] + "\n") + task["read_output"]
        result["correct"] = answer in (expected, expected + "\n")
        return result

    code = source(answer)
    if not code.strip() or len(code.encode()) > 8192:
        return result
    if skill == "repair":
        original = context.open_file(HERE / "fixtures" / size, task["entry"])
        code = _repair(original, task, code)
        if code is None or len(code.encode()) > 8192:
            return result
    start = time.monotonic_ns()
    run = _verify(command, task, code)
    result.update(compiled=run["compiled"], correct=_passes(run, task),
                  native_ms=run["native_ms"], wasi_ms=run["wasi_ms"],
                  verify_ms=round((time.monotonic_ns() - start) / 1_000_000))
    return result


def controls(command, seed=0):
    """Check all original files, read outputs, known bugs and reference solutions."""
    for size, count in SIZES.items():
        build = _task(size, "build", seed)
        if not score(size, "build", "", build["source"], "stop", command, seed=seed)["correct"]:
            raise ValueError(f"Failed build reference for {size}")
        task = _task(size, "repair", seed)
        root = HERE / "fixtures" / size
        files = context.index(root, "files").splitlines()
        if len(files) != count or task["entry"] not in files:
            raise ValueError(f"Unexpected project inventory for {size}")
        for name in files:
            original = context.open_file(root, name)
            cases = [[task["read_args"], task["read_output"]]] if name == task["entry"] else []
            control = {"cases": cases}
            if not _passes(_verify(command, control, original), control):
                raise ValueError(f"Failed original program or read output for {size}/{name}")
            if name != task["entry"]:
                continue
            before = _verify(command, task, original)
            if (not before["compiled"] or not before["tests"] or before["disagreement"]
                    or any(status != 0 for status, _ in before["native"])
                    or before["passed"] == len(task["cases"])):
                raise ValueError(f"Expected a wrong answer before repair for {size}")
            helper = _helper(original, task)[0]
            if helper.count(task["before"]) != 1:
                raise ValueError(f"Expected one reference edit for {size}")
            fixed = helper.replace(task["before"], task["after"])
            if not score(size, "repair", name, fixed, "stop", command, seed=seed)["correct"]:
                raise ValueError(f"Failed reference repair for {size}")
