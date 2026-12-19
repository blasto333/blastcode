"""Score reviewed replies only. Use a disposable offline machine with no secrets."""
import argparse
import hashlib
import json
import os
from pathlib import Path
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
    group.add_argument("--probes", action="store_true", help="Use the four extra tasks")
    group.add_argument("--holdout", action="store_true", help="Use the eight fresh tasks")
    args = parser.parse_args()
    digest = hashlib.sha256((args.reviewed / "llms.txt").read_bytes()).hexdigest()
    tasks = HERE / ("holdout.json" if args.holdout else "probes.json" if args.probes else "tasks.json")
    reports = []
    for task in json.loads(tasks.read_text(encoding="utf-8")):
        path = args.reviewed / (task["id"] + ".json")
        reply = json.loads(path.read_text(encoding="utf-8"))
        if task["id"] != reply["id"] or reply["context_sha256"] != digest:
            raise SystemExit(f"Wrong task or context for {path}")
        with tempfile.TemporaryDirectory() as tmp:
            try:
                row = score(args.blasto.resolve() if args.blasto else None, task, reply, Path(tmp))
            except subprocess.TimeoutExpired:
                row = {"id": task["id"], "compiled": False, "error": "timeout",
                       "passed": 0, "cases": len(task["cases"])}
        row["success"] = row["compiled"] and row["passed"] == row["cases"] and row.get("tests", True)
        row["finish"] = reply["finish"]
        row["completion_tokens"] = reply["usage"]["completion_tokens"]
        row["prompt_tokens"] = reply["usage"]["prompt_tokens"]
        reports.append(row)
    print(json.dumps(reports, indent=2))


if __name__ == "__main__":
    main()
