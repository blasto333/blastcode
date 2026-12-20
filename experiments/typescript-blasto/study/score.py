"""Validate fixtures or score reviewed replies on Linux. Never execute JavaScript replies."""
import argparse
from concurrent.futures import ProcessPoolExecutor
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

import collect
from tasks import tasks

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
BLASTO = ROOT / "target/release/blasto"
WASI = ROOT / "tests/wasi.mjs"
FAILED = dict(compiled=False, behavior=False, types=False, names=False, correct=False)
FIELDS = {"model", "arm", "id", "skill", "reply", "manifest_sha256", "prompt_sha256",
          "finish_reason", "seconds", "batch_seconds", "prompt_tokens", "completion_tokens"}

# Parse in one Node process. Only this fixed command is executable, even for invalid input.
LOWER = """
import { readFileSync } from 'node:fs'
import { lower } from '../lower.mjs'
const answers = JSON.parse(readFileSync(0, 'utf8'))
console.log(JSON.stringify(answers.map(([source, arm]) => {
  if (!source || arm === 'current') return { code: source }
  try {
    const expanded = arm === 'expanded'
    return { code: lower(source, 'answer.ts', expanded ? 'familiar' : arm, expanded).code }
  } catch (error) {
    if (error.constructor !== Error) throw error
    return { error: error.message }
  }
})))
"""


def proposal(row, task):
    """Accept one presentation fence around a complete program. Never patch answers."""
    text = row["reply"]
    if row["skill"] == "write":
        fence = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.DOTALL)
        return fence[1] if fence else text
    if row["skill"] == "repair":
        lines = task["broken"][row["arm"]].split("\n")
        replacement = text.removesuffix("\n").removesuffix("\r")
        if replacement.strip() and replacement.splitlines() == [replacement]:
            lines[task["line"] - 1] = replacement
            return "\n".join(lines)
    return None


def replies(paths, suite, saved=False):
    stamp = collect.verify(HERE / "manifest.json")
    for path in paths:
        for line in path.read_bytes().splitlines():
            row = json.loads(line)
            if saved:
                row = {k: row[k] for k in FIELDS}
            if row.keys() != FIELDS or not isinstance(row["reply"], str):
                raise ValueError(f"Expected raw collector rows in {path}")
            task = suite[row["id"]]
            body = collect.request(row["model"], row["arm"], task)
            if (row["arm"] not in collect.ARMS or row["model"] not in collect.MODELS
                    or row["skill"] != task["skill"] or row["manifest_sha256"] != stamp
                    or row["prompt_sha256"] != collect.digest(body)):
                raise ValueError(f"Wrong protocol or question for {row['id']}")
            code = proposal(row, task) if row["finish_reason"] == "stop" else None
            yield row, code


def references(suite):
    for task in suite.values():
        for arm, source in task["source"].items():
            row = dict(arm=arm, id=task["id"], skill=task["skill"])
            yield dict(row, mutant=False), source
            if "broken" in task:
                broken = task["broken"][arm]
                pairs = zip(source.split("\n"), broken.split("\n"), strict=True)
                if [i for i, (a, b) in enumerate(pairs, 1) if a != b] != [task["line"]]:
                    raise ValueError(f"Invalid defect in {task['id']}")
                yield dict(row, mutant=True), broken


def prepare(entries):
    entries = list(entries)
    data = [(source, row["arm"]) for row, source in entries]
    output = subprocess.run(["node", "--input-type=module", "-e", LOWER], cwd=HERE,
                            input=json.dumps(data).encode(), stdout=subprocess.PIPE, check=True)
    for (row, source), parsed in zip(entries, json.loads(output.stdout), strict=True):
        if "error" in parsed:
            row.update(error="lower", detail=parsed["error"])
        code = parsed.get("code")
        if code:
            row["review_sha256"] = collect.digest([source, code])
        yield row, source, code


def compiler(work, command, *args):
    env = {k: os.environ[k] for k in ("PATH", "HOME", "RUSTUP_HOME", "CARGO_HOME") if k in os.environ}
    return subprocess.run([BLASTO, command, "main.blasto", *args], cwd=work, timeout=60,
                          env=env, stdin=subprocess.DEVNULL, capture_output=True)


def check_program(job):
    import isolate

    code, task_id = job
    task = SUITE[task_id]
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        (work / "main.blasto").write_text(code, encoding="utf-8")
        native, wasm = str(work / "program"), str(work / "program.wasm")
        for dest, options in ((native, []), (wasm, ["--target", "wasm32-wasip1"])):
            build = compiler(work, "build", *options, "-o", dest)
            if build.returncode:
                return dict(FAILED, error="build", detail=build.stderr.decode(errors="replace")[:400])
        doc = compiler(work, "doc", "--json")
        doc.check_returncode()
        functions = json.loads(doc.stdout)["functions"]
        main = next(f["signature"] for f in functions if f["name"] == "main")
        args = main.split("(", 1)[1].split(")", 1)[0]
        params = [p.split(": ") for p in args.split(", ") if p]
        names = [p[0] for p in params] == [p[0] for p in task["params"]]
        types = [p[1] for p in params] == [p[1] for p in task["params"]]
        outcomes = []
        for command in ([native], ["node", "--no-warnings", str(WASI), wasm]):
            cases = []
            for argv, expected in task["cases"]:
                try:
                    run = isolate.run([*command, *argv], work)
                    cases.append(run.returncode == 0 and run.stdout == expected.encode())
                except subprocess.TimeoutExpired:
                    cases.append(False)
            outcomes.append(cases)
        linux, wasi = outcomes
        behavior = all(linux) and all(wasi)
        return dict(compiled=True, names=names, types=types, behavior=behavior,
                    native_cases=linux, wasi_cases=wasi, correct=names and types and behavior)


def evaluate(rows, approved, jobs):
    # Only the two trusted fixture variants or exact approved source pairs reach the compiler.
    queue = {}
    for row, _, code in rows:
        if approved is not None:
            if row["skill"] == "read":
                expected = SUITE[row["id"]]["cases"][0][1]
                row["correct"] = (row["finish_reason"] == "stop"
                                  and row["reply"] in (expected, expected.removesuffix("\n")))
                continue
            if row["finish_reason"] != "stop":
                row.update(FAILED, error="truncated")
                continue
            if code and row["review_sha256"] not in approved:
                row.update(FAILED, error="unreviewed")
                continue
        if not code:
            row.update(FAILED)
            row.setdefault("error", "invalid_edit" if row["skill"] == "repair" else "empty")
            continue
        queue.setdefault((code, row["id"]), []).append(row)
    with ProcessPoolExecutor(max_workers=jobs) as pool:
        for group, result in zip(queue.values(), pool.map(check_program, queue), strict=True):
            for row in group:
                row.update(result)


def valid_reference(row):
    if not row["mutant"]:
        return row["correct"]
    return (row["compiled"] and row["names"] and row["types"]
            and not row["behavior"] and row["native_cases"] == row["wasi_cases"])


SUITE = {t["id"]: t for t in tasks()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--references", action="store_true", help="Check authored solutions and defects")
    modes.add_argument("--prepare", action="store_true", help="List unique sources for manual inspection")
    modes.add_argument("--reviewed", type=Path, help="Allowlist with one reviewed SHA-256 per line")
    parser.add_argument("--jobs", type=int, default=2)
    parser.add_argument("files", type=Path, nargs="*")
    args = parser.parse_args()
    if args.references == bool(args.files):
        parser.error("Provide reply files only for --prepare or --reviewed")
    rows = list(prepare(references(SUITE) if args.references else replies(args.files, SUITE)))
    if args.prepare:
        seen = set()
        for row, source, code in rows:
            if code and row["review_sha256"] not in seen:
                seen.add(row["review_sha256"])
                print(json.dumps(dict(sha256=row["review_sha256"], source=source, blasto=code)))
        return
    approved = set(args.reviewed.read_text().splitlines()) if args.reviewed else None
    evaluate(rows, approved, args.jobs)
    failed = False
    for row, _, _ in rows:
        print(json.dumps(row))
        if args.references and not valid_reference(row):
            print("Reference error", json.dumps(row), file=sys.stderr)
            failed = True
    if failed:
        raise SystemExit("Reference checks failed")


if __name__ == "__main__":
    main()
