"""Check 50 small repairs with the real CLI. No provider or credentials needed."""
import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import platform
import subprocess
from tempfile import TemporaryDirectory
from time import perf_counter

from repair_cases import BUGS, cases


def run(command, work):
    start = perf_counter()
    process = subprocess.run(command, cwd=work, stdin=subprocess.DEVNULL,
                             timeout=120, capture_output=True)
    elapsed = round(1000 * (perf_counter() - start), 2)
    report = json.loads(process.stdout)
    if process.returncode != (1 if report.get("ok") is False else 0):
        raise RuntimeError("Unexpected Blasto exit status")
    return report, elapsed


def check(cli, case, folder, args):
    name = case["id"]
    fn = case["function"]
    source = case["source"].encode()
    target = {"rev": sha256(source).hexdigest(), "id": fn + ".body"}
    (folder / "program.blasto").write_bytes(source)
    command = [cli, "replay", "program.blasto", "--function", fn, "--json"]
    failure, elapsed = run(command, folder)
    if (failure.get("rev") != target["rev"] or failure.get("id") != target["id"]
            or failure["failure"]["got"] == failure["failure"]["want"]):
        raise RuntimeError(f"Did not reproduce {name}")
    row = {"case": name, "reproduce_ms": elapsed, "attempts": []}
    if args.export:
        # Only the public program and normal replay request leave the temporary folder.
        path = args.export / name
        path.mkdir()
        (path / "program.blasto").write_bytes(source)
        (path / "request.json").write_text(json.dumps(failure) + "\n", encoding="utf-8")
        return row

    row.update(task=fn, category=case["category"])
    (folder / "extra.tests").write_text(case["hidden"], encoding="utf-8")
    for kind in (["saved"] if args.replies else ["overfit", "correct"]):
        if args.replies:
            reply = args.replies / (name + ".json")
            if reply.is_symlink() or not reply.is_file():
                row["attempts"].append({"kind": kind, "outcome": "missing"})
                continue
        else:
            reply = folder / "reply.json"
            reply.write_text(json.dumps({**target, "replace": case[kind]}), encoding="utf-8")
        report, ms = run([cli, "fix", "program.blasto", "--function", fn, "--json",
                          "--reply", reply, "--hidden-tests", "extra.tests"], folder)
        if (folder / "program.blasto").read_bytes() != source:
            raise RuntimeError(f"Source changed during {name}")
        if report["ok"]:
            expected = {**target, "status": "verified", "tests": 1, "hidden_tests": 3,
                        "targets": ["native", "wasm32-wasip1"], "applied": False,
                        "model_called": False}
            if not all(report.get(k) == v for k, v in expected.items()):
                raise RuntimeError(f"Incomplete verification for {name}")
            outcome = "verified"
        else:
            outcome = report["code"]
        controls = {"overfit": "hidden_regression", "correct": "verified"}
        if kind in controls and outcome != controls[kind]:
            raise RuntimeError(f"{name}: {kind} gave {outcome}")
        row["attempts"].append({"kind": kind, "outcome": outcome, "verify_ms": ms})
    return row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    executable = "blasto.exe" if platform.system() == "Windows" else "blasto"
    parser.add_argument("--blasto", type=Path, default=Path("target/release") / executable)
    parser.add_argument("--quick", action="store_true", help="use five cases, one per category")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--export", type=Path, help="write public examples to a new folder")
    mode.add_argument("--replies", type=Path, help="check one saved CASE.json per example")
    args = parser.parse_args()
    cli = args.blasto.resolve(strict=True)
    dataset = list(cases())
    if len({case["id"] for case in dataset}) != 50 or len(dataset) != 50:
        raise RuntimeError("Expected 50 distinct case IDs")
    if args.quick:
        # Take the first task's first bug, second task's second bug, etc.
        dataset = [dataset[i * len(BUGS) + i] for i in range(len(BUGS))]
    if args.export:
        args.export = args.export.absolute()
        args.export.mkdir()
    if args.replies:
        args.replies = args.replies.absolute()
        if not args.replies.is_dir():
            parser.error("choose a folder containing saved replies")
    start = perf_counter()
    rows = []
    for case in dataset:
        with TemporaryDirectory() as tmp:
            rows.append(check(cli, case, Path(tmp), args))
    elapsed = round(perf_counter() - start, 3)
    outcomes = Counter(a["outcome"] for row in rows for a in row["attempts"])
    mode_name = "export" if args.export else "saved" if args.replies else "controls"
    print(json.dumps({"schema": 1, "mode": mode_name, "os": platform.system(),
                      "arch": platform.machine(), "python": platform.python_version(),
                      "compiler_sha256": sha256(cli.read_bytes()).hexdigest(),
                      "suite_sha256": sha256(json.dumps(dataset, sort_keys=True).encode()).hexdigest(),
                      "cases": len(rows), "seconds": elapsed, "outcomes": outcomes, "results": rows},
                     indent=2))
    if args.replies and outcomes["verified"] != len(rows):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
