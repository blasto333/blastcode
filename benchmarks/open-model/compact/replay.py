"""Check reference programs or replay manually reviewed replies offline on Linux."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import infer
from correct import apply_edits
from score import source


def sandbox(blasto):
    # Only toolchains and the two drivers enter the new namespace. No repository or journal.
    tool = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    if (not tool.is_absolute() or not (tool / "bin/rustc").is_file()
            or not (tool / "lib/rustlib/wasm32-wasip1/lib").is_dir()):
        raise ValueError("expected a local Rust toolchain with wasm32-wasip1")
    return [
        "bwrap", "--unshare-all", "--unshare-user", "--disable-userns",
        "--new-session", "--die-with-parent", "--clearenv",
        "--setenv", "HOME", "/tmp", "--setenv", "PATH", "/tool/bin:/tools:/usr/bin:/bin",
        "--ro-bind", "/usr", "/usr", "--symlink", "usr/bin", "/bin",
        "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
        "--proc", "/proc", "--dev", "/dev", "--ro-bind", tool, "/tool",
        "--symlink", Path(shutil.which("cc")).resolve(), "/tools/cc",
        "--ro-bind", blasto.resolve(strict=True), "/tools/blasto",
        "--ro-bind", Path(shutil.which("node")).resolve(), "/tools/node",
        "--ro-bind", HERE / "worker.py", "/worker.py",
        "--ro-bind", HERE.parents[2] / "tests/wasi.mjs", "/wasi.mjs",
        "--size", str(128 << 20), "--tmpfs", "/tmp", "--chdir", "/tmp",
        "prlimit", "--cpu=30", "--fsize=33554432", "--nofile=256", "--core=0",
        "--nproc=1024", "--", "python3", "-IBS", "/worker.py",
    ]


def reviewed(path, digest):
    data = path.read_bytes()
    if infer.digest(data) != digest:
        raise ValueError("reviewed journal SHA-256 mismatch")
    manifest = json.loads(infer.PROTOCOL.read_bytes())["requests"]
    requests = {tuple(key.split("/")): value for key, value in manifest.items()}
    fields = ("model", "arm", "skill", "id")
    rows, seen = [], set()
    for line in data.splitlines():
        row = json.loads(line.decode())
        if not isinstance(row, dict) or not all(
                isinstance(row.get(k), str) for k in (*fields, "text", "finish")):
            raise ValueError("invalid journal row")
        key = tuple(row[k] for k in fields)
        if key in seen or key not in requests or row.get("request") != requests[key]:
            raise ValueError("duplicate or unknown request in reviewed journal")
        seen.add(key)
        if row["skill"] == "write":
            rows.append(row)
    if not rows:
        raise ValueError("no writing replies in reviewed journal")
    return rows


def rejected(error):
    return dict(compiled=False, params=False, names=False, tests=False, passed=0,
                disagreement=False, error=error)


def run(command, task, code, mode):
    inputs = [] if mode == "suggest" else [args for args, _ in task["cases"]]
    payload = json.dumps(dict(mode=mode, source=code, inputs=inputs)).encode()
    # Fail closed on isolation, compiler infrastructure or worker errors.
    raw = subprocess.check_output(command, input=payload, timeout=120,
                                  stderr=subprocess.PIPE, env={"PATH": "/usr/bin:/bin"})
    result = json.loads(raw)
    timing = {}
    if mode == "measure":
        timing = {key: result[key] for key in ("native_ms", "wasi_ms")}
    if result["error"]:
        return {**rejected(result["error"]), **timing}, result.get("edits")
    if mode == "suggest":
        return None, None
    native, wasi = result["native"], result["wasi"]
    passed = sum(a == b == [0, expected + "\n"] for a, b, (_, expected)
                 in zip(native, wasi, task["cases"], strict=True))
    return dict(compiled=True, params="params" not in task or result["params"] == task["params"],
                names="names" not in task or result["names"] == task["names"],
                tests=result["tests"], passed=passed, disagreement=native != wasi,
                error=None, native=native, wasi=wasi, **timing), None


def replay(command, tasks, rows, args):
    observations, candidates = [], []
    mode = "suggest" if args.suggestions_only else "first" if args.reviewed else "verify"
    for row in rows:
        identity = dict(model=row["model"], arm=row["arm"], id=row["id"],
                        sha256=infer.digest(row["text"].encode()))
        code = source(row["text"])
        if row["finish"] != "stop":
            first, edits = rejected("unfinished"), None
        else:
            first, edits = run(command, tasks[row["id"]], code, mode)
        entry = dict(**identity, first=first, after=None)
        observations.append(entry)
        if edits:
            candidates.append((entry, dict(**identity, code=apply_edits(code, edits))))

    # Bind the second review to exactly the copies being executed, in journal order.
    data = b"".join((json.dumps(copy) + "\n").encode() for _, copy in candidates)
    if args.suggestions_only:
        sys.stdout.buffer.write(data)
        return
    if (candidates or args.edits_sha256 is not None) and infer.digest(data) != args.edits_sha256:
        raise ValueError("review --suggestions-only output and supply its exact --edits-sha256")
    for entry, copy in candidates:
        after, _ = run(command, tasks[entry["id"]], copy["code"], "verify")
        entry["after"] = dict(**after, code=copy["code"])

    for entry in observations:
        print(json.dumps(entry))
        if args.references:
            first = entry["first"]
            if (not all(first[k] for k in ("compiled", "params", "names", "tests"))
                    or first["passed"] != len(tasks[entry["id"]]["cases"]) or first["disagreement"]):
                raise SystemExit(f"reference failed: {entry['id']}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--blasto", type=Path, required=True)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--references", action="store_true")
    mode.add_argument("--reviewed", type=Path, help="Manually reviewed journal")
    parser.add_argument("--sha256", help="SHA-256 of that journal at review time")
    edits = parser.add_mutually_exclusive_group()
    edits.add_argument("--suggestions-only", action="store_true",
                       help="Print compiler proposals for review without running any answers")
    edits.add_argument("--edits-sha256", help="SHA-256 of reviewed --suggestions-only output")
    args = parser.parse_args()
    if "CI" in os.environ or "GITHUB_ACTIONS" in os.environ:
        parser.error("offline replay is disabled in CI")
    if (args.reviewed is None) != (args.sha256 is None):
        parser.error("use --reviewed and --sha256 together")
    if args.references and (args.suggestions_only or args.edits_sha256 is not None):
        parser.error("compiler suggestions are only for --reviewed replies")
    infer.verify()
    tasks, references = {}, []
    for skill in ("read", "write"):
        fixtures = HERE.parent / "evaluation" / f"compact-{skill}.json"
        for task in json.loads(fixtures.read_bytes()) if args.references else infer.tasks(skill):
            if skill == "read":
                task["cases"] = [(task["args"], task["expected"])]
            tasks[task["id"]] = task
            references.append(dict(model="reference", arm=skill, id=task["id"],
                                   text=task["source"], finish="stop"))
    rows = references if args.references else reviewed(args.reviewed, args.sha256)
    replay(sandbox(args.blasto), tasks, rows, args)


if __name__ == "__main__":
    main()
