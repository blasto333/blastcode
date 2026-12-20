"""Score reviewed replies only. Use a disposable offline machine with no secrets."""
import argparse
import hashlib
import json
import os
from pathlib import Path
from generate import live_path
import re
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
WASI = HERE.parents[1] / "tests/wasi.mjs"


def source(text):
    # A single outer Markdown fence is presentation. Never repair the code.
    fence = re.fullmatch(r"```\w*\n(.*)\n```", text.strip(), re.DOTALL)
    return fence[1] if fence else text


def run(work, *args):
    return subprocess.run(args, cwd=work, stdin=subprocess.DEVNULL, capture_output=True,
                          env={k: os.environ[k] for k in ("PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME")
                               if k in os.environ}, timeout=30)


def score(cli, task, reply, work):
    rust = cli is None
    path = work / ("main.rs" if rust else "main.blasto")
    code = source(reply["text"])
    path.write_text(code, encoding="utf-8")
    report = {"id": task["id"], "compiled": False, "passed": 0, "cases": len(task["cases"])}
    for target in [[], ["--target", "wasm32-wasip1"]]:
        dest = work / ("program.wasm" if target else "program")
        if rust:
            result = run(work, "rustc", "--edition=2021", path, *target, "-o", dest)
        else:
            result = run(work, cli, "build", path, *target, "-o", dest)
        if result.returncode:
            if rust:
                errors = re.findall(r"error\[(E[0-9]+)\]", result.stderr.decode(errors="replace"))
                report["error"] = errors[0] if errors else "compile"
            else:
                check = run(work, cli, "check", path, "--json")
                report["error"] = json.loads(check.stdout).get("code", "build")
            return report
        program = ["node", "--no-warnings", WASI, dest] if target else [dest]
        outcomes = []
        for args, want in task["cases"]:
            output = run(work, *program, *args)
            outcomes.append(output.returncode == 0 and output.stdout == (want + "\n").encode())
        if not target:
            native = outcomes
    report["compiled"] = True
    report["passed"] = sum(a and b for a, b in zip(native, outcomes))
    report["case_status_disagreement"] = native != outcomes
    if not rust and "params" in task:
        docs = run(work, cli, "doc", path, "--json")
        if docs.returncode:
            raise RuntimeError("Cannot read the compiled program's signature")
        functions = {f["name"]: f for f in json.loads(docs.stdout)["functions"]}
        args = functions["main"]["signature"].split("(", 1)[1].split(")", 1)[0]
        types = [param.split(":")[-1].strip() for param in args.split(",") if param.strip()]
        report["params_match"] = task["params"] == types
        # Ask the compiler, since a test may share a line with a function.
        native_test = run(work, cli, "test", path, "--json")
        if json.loads(native_test.stdout).get("code") != "no_tests":
            wasm_test = run(work, cli, "test", path, "--target", "wasm32-wasip1", "--json")
            report["inline_tests"] = native_test.returncode == 0 and wasm_test.returncode == 0
        if task.get("helper"):
            report["declares_helper"] = task["helper"] in functions
    if task["id"] == "tests":
        if rust:
            test = run(work, "rustc", "--edition=2021", "--test", path, "-o", "suite")
            report["tests"] = False
            if not test.returncode:
                tests = run(work, work / "suite")
                report["tests"] = bool(tests.returncode == 0 and re.search(rb"\b2 passed;", tests.stdout))
        else:
            report["tests"] = True
            for target in [[], ["--target", "wasm32-wasip1"]]:
                tests = run(work, cli, "test", path, "--json", *target)
                if tests.returncode or json.loads(tests.stdout).get("tests") != 2:
                    report["tests"] = False
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    compiler = parser.add_mutually_exclusive_group(required=True)
    compiler.add_argument("--blasto", type=Path)
    compiler.add_argument("--rust", action="store_true")
    parser.add_argument("--reviewed", required=True, type=Path, help="Directory of manually reviewed replies")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--fresh-v2", action="store_true", help="Use the independent follow-up writing tasks")
    group.add_argument("--focus", action="store_true", help="Use the focused guides writing tasks")
    group.add_argument("--cards", action="store_true", help="Use the short examples writing tasks")
    group.add_argument("--compose", action="store_true", help="Use the two-input text tasks")
    group.add_argument("--inputs", action="store_true", help="Use the multi-input tasks")
    group.add_argument("--spacing", action="store_true", help="Use the spacing tasks")
    group.add_argument("--mixed", action="store_true", help="Use the mixed writing tasks")
    group.add_argument("--labels", action="store_true", help="Use the label and decision tasks")
    group.add_argument("--paired", action="store_true", help="Use the paired writing study")
    group.add_argument("--print", dest="printing", action="store_true", help="Use 24 output formatting tasks")
    group.add_argument("--transfer", action="store_true", help="Use the independent text transfer set")
    group.add_argument("--text", action="store_true", help="Use 16 text writing tasks")
    group.add_argument("--probes", action="store_true", help="Use the four extra tasks")
    group.add_argument("--holdout", action="store_true", help="Use the eight fresh tasks")
    group.add_argument("--fresh", action="store_true", help="Use the second set of 16 writing tasks")
    group.add_argument("--blind", action="store_true", help="Use the 32 writing tasks")
    args = parser.parse_args()
    record_hash = (args.paired or args.printing or args.labels or args.spacing or args.mixed
                   or args.inputs or args.compose or args.cards or args.focus or args.fresh_v2)
    typed = record_hash or args.fresh or args.blind or args.text or args.transfer
    if args.rust and typed:
        parser.error("this task set needs the Blasto compiler")
    digest = hashlib.sha256((args.reviewed / "llms.txt").read_bytes()).hexdigest()
    tasks = HERE / ("holdout.json" if args.holdout else "probes.json" if args.probes else "tasks.json")
    if args.fresh:
        tasks = HERE / "fresh-writing.json"
    if args.blind:
        tasks = HERE / "blind-writing.json"
    if args.text or args.transfer:
        tasks = HERE / ("text-transfer.json" if args.transfer else "text-writing.json")
    if args.paired:
        tasks = HERE / "paired-writing.json"
    if args.printing:
        tasks = HERE / "print-writing.json"
    if args.labels:
        tasks = HERE / "labels-writing.json"
    if args.spacing:
        tasks = HERE / "spacing-writing.json"
    if args.mixed:
        tasks = HERE / "mixed-writing.json"
    if args.inputs:
        tasks = HERE / "header-writing.json"
    if args.compose:
        tasks = HERE / "compose-writing.json"
    if args.cards:
        tasks = HERE / "cards-writing.json"
    if args.focus:
        tasks = HERE / "focus-writing.json"
    if args.fresh_v2:
        tasks = HERE / "fresh-writing-v2/tasks.json"
    reports = []
    data = live_path(tasks).read_bytes()
    suite = hashlib.sha256(data).hexdigest()
    for task in json.loads(data):
        path = args.reviewed / (task["id"] + ".json")
        reply = json.loads(path.read_text(encoding="utf-8"))
        if (task["id"] != reply["id"] or reply["context_sha256"] != digest
                or reply.get("suite_sha256", suite) != suite):
            raise SystemExit(f"Wrong task or context for {path}")
        with tempfile.TemporaryDirectory() as tmp:
            try:
                row = score(args.blasto.resolve() if args.blasto else None, task, reply, Path(tmp))
            except subprocess.TimeoutExpired:
                row = {"id": task["id"], "compiled": False, "error": "timeout",
                       "passed": 0, "cases": len(task["cases"])}
        row["success"] = row["compiled"] and row["passed"] == row["cases"] and row.get("tests", True)
        if typed:
            row["signature_pass"] = row["success"] and row["params_match"] and row.get("declares_helper", True)
            row["checked_pass"] = row["signature_pass"] and row.get("inline_tests", True)
            if task.get("loop") or task.get("helper"):
                row["needs_source_review"] = True
        row["finish"] = reply["finish"]
        row["completion_tokens"] = reply["usage"]["completion_tokens"]
        row["prompt_tokens"] = reply["usage"]["prompt_tokens"]
        if record_hash:
            row["reply_sha256"] = hashlib.sha256(reply["text"].encode()).hexdigest()
        reports.append(row)
    print(json.dumps(reports, indent=2))


if __name__ == "__main__":
    main()
