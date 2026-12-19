"""Run checked references, then separately score source files inspected by a reviewer."""
import argparse
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from isolate import sandbox
from study import ARMS, cases, source, vectors, verify

TARGETS = {"native": (), "wasi": ("--target", "wasm32-wasip1")}
LIMITS = {124: "timeout", 125: "output_limit"}


def check(report):
    if report.returncode in LIMITS:
        return dict(ok=False, code=LIMITS[report.returncode], message=report.stderr.decode())
    obj = json.loads(report.stdout)
    if report.returncode != int(not obj["ok"]):
        raise RuntimeError(report)
    return obj


def run_program(cli, code, task, *, suggest=False):
    result = {"built": False, "outputs": False}
    with sandbox(cli, code) as run:
        info = check(run("blasto", "check", "main.blasto", "--json",
                         *(["--suggest"] if suggest else [])))
        if not info["ok"]:
            result["error"] = info["code"]
            result["message"] = info["message"]
            if suggest and info.get("edits"):
                result["edits"] = info["edits"]
            return result
        doc = run("blasto", "doc", "main.blasto", "--json")
        if doc.returncode in LIMITS:
            return dict(result, error="doc_" + LIMITS[doc.returncode])
        if doc.returncode:
            raise RuntimeError(doc)
        main = next(f for f in json.loads(doc.stdout)["functions"] if f["name"] == "main")
        args = main["signature"].split("(", 1)[1].split(")", 1)[0]
        result["params"] = [field.split(":")[-1].strip() for field in args.split(",") if field.strip()]
        result["signature"] = result["params"] == task.get("params", ["u32"]) if "task" in task else True
        for target, flags in TARGETS.items():
            dest = "program" if not flags else "program.wasm"
            build = run("blasto", "build", "main.blasto", *flags, "-o", dest)
            if build.returncode:
                result["error"] = target + "_build"
                result["message"] = build.stderr.decode(errors="replace")[:500]
                return result
            program = ("node", "--no-warnings", "wasi.mjs", dest) if flags else ("./program",)
            outcomes = []
            for argv, want in vectors(task):
                proc = run(*program, *argv)
                outcomes.append(proc.returncode == 0 and proc.stdout == (want + "\n").encode())
            result[target] = outcomes
        result["built"] = True
        result["outputs"] = all(all(result[t]) for t in TARGETS)
        if suggest or "test" in code:
            test = run("blasto", "test", "main.blasto", "--json")
            if test.returncode in LIMITS:
                result["tests"] = False
                result["error"] = "test_" + LIMITS[test.returncode]
            elif json.loads(test.stdout).get("code") != "no_tests":
                wasm = run("blasto", "test", "main.blasto", *TARGETS["wasi"], "--json")
                result["tests"] = test.returncode == wasm.returncode == 0
    return result


def references(clis):
    # Reading sources and six writing references also supply the repair oracles.
    for name, (_, task) in cases()["repair"].items():
        for arm, other in (ARMS, ARMS[::-1]):
            for invalid in (source(task, other), source(task, arm, True)):
                with sandbox(clis[arm], invalid) as run:
                    if check(run("blasto", "check", "main.blasto", "--json")).get("code") != "parse":
                        raise ValueError((name, arm, "expected parse rejection"))
            result = run_program(clis[arm], source(task, arm), task)
            if not result["outputs"] or not result["signature"]:
                raise ValueError((name, arm, result))
            yield dict(id=name, arm=arm, inputs=len(vectors(task)), verified=True)


def restored_word(code, correct, arm):
    # Anchor the edit to the first loop. Do not normalize the rest of the source.
    match = re.search(r"(?m)^ *for \w+( " + arm + " )", correct)
    start, end = match.span(1)
    pattern = (re.escape(correct[:start]) + r"[ \t]+(\S+)[ \t]+" +
               re.escape(correct[end:].removesuffix("\n")) + r"\n?")
    edited = re.fullmatch(pattern, code)
    return edited[1] if edited else None


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stock", type=Path)
    parser.add_argument("experimental", type=Path)
    args = parser.parse_args()
    verify()
    for result in references(dict(zip(ARMS, (args.stock, args.experimental)))):
        print(json.dumps(result), flush=True)
