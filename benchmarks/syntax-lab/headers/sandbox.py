"""Replay reviewed answers in fresh, bounded Linux namespaces. No host fallback."""
import argparse
import json
from pathlib import Path
from runpy import run_path
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
EXP = run_path(str(HERE / "experiment.py"))
SOURCE = run_path(str(EXP["BENCH"] / "score.py"))["source"]


def isolate(blasto, source, cases):
    toolchain = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    worker = HERE / "worker.py"
    wasi = HERE.parents[2] / "tests/wasi.mjs"
    cmd = [
        "bwrap", "--unshare-all", "--unshare-user", "--disable-userns", "--die-with-parent", "--new-session",
        "--clearenv", "--setenv", "HOME", "/tmp", "--setenv", "PATH", "/tool/bin:/tools:/usr/bin:/bin",
        "--ro-bind", "/usr", "/usr", "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib",
        "--symlink", "usr/lib64", "/lib64", "--proc", "/proc", "--dev", "/dev",
        "--symlink", Path(shutil.which("cc")).resolve(), "/tools/cc",
        "--ro-bind", toolchain, "/tool", "--ro-bind", blasto, "/tools/blasto",
        "--ro-bind", Path(shutil.which("node")).resolve(), "/tools/node",
        "--ro-bind", worker, "/worker.py", "--ro-bind", wasi, "/wasi.mjs",
        "--size", str(128 << 20), "--tmpfs", "/tmp", "--chdir", "/tmp",
        "prlimit", "--cpu=30", "--fsize=33554432", "--nofile=256", "--core=0",
        "--nproc=1024", "--", "python3", "-IB", "/worker.py",
    ]
    # Supply arguments only. Keep the answer key and the repository outside.
    payload = json.dumps({"source": source, "cases": [args for args, _ in cases]})
    return json.loads(subprocess.check_output(cmd, input=payload, text=True, timeout=90))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--confirm", action="store_true")
    parser.add_argument("--blasto", type=Path, required=True)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--reviewed", type=Path, help="Reviewed records.jsonl")
    mode.add_argument("--references", action="store_true", help="Verify trusted reference programs only")
    parser.add_argument("--rebuilt", action="store_true",
                        help="Allow an independently built compiler after verifying its source")
    args = parser.parse_args()
    EXP["check"](args.confirm)
    folder = HERE / "confirm" if args.confirm else HERE
    blasto = args.blasto.resolve(strict=True)
    pin = json.loads((folder / "protocol.json").read_bytes())["binary_sha256"]
    if EXP["digest"](blasto.read_bytes()) != pin and not args.rebuilt:
        parser.error("Compiler digest differs. Check the source and build before using --rebuilt")
    tasks = dict(EXP["tasks"](args.confirm))
    if args.references:
        for pair, task in tasks.items():
            run = isolate(blasto, task["source"], task["cases"])
            expected = [[0, want + "\n"] for _, want in task["cases"]]
            for target in ("native", "wasi"):
                if run[target].get("outputs") != expected or not run[target].get("inline_pass", True):
                    raise ValueError(f"Reference mismatch: {target} {pair}")
            print("passed", pair, flush=True)
        return
    reviewed = args.reviewed.read_bytes()
    if EXP["digest"](reviewed) != (folder / "reviewed.sha256").read_text().strip():
        parser.error("Review the exact answers before replay")
    for row in map(json.loads, reviewed.splitlines()):
        pair = row["pair"]
        code = SOURCE(row["answer"]["text"])
        run = isolate(blasto, code, tasks[pair]["cases"])
        print(json.dumps(dict(model=row["model"], arm=row["arm"], pair=pair,
                              source_sha256=EXP["digest"](code.encode()), run=run)), flush=True)


if __name__ == "__main__":
    main()
