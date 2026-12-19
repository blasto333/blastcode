"""Run trusted controls or an exact, manually reviewed journal. Linux only, never in CI."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
PROFILES = ("blasto", "python", "rust")


def clean(text):
    # Remove one final line ending and one complete outer fence. Preserve indentation.
    text = re.sub(r"\r?\n\Z", "", text)
    fence = re.fullmatch(r"```\w*\r?\n(.*?)\r?\n```", text, re.DOTALL)
    return fence[1] if fence else text


def sandbox(blasto):
    # Mount toolchains only. The repository, journal and expected values stay outside.
    tool = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    if not tool.is_absolute() or not (tool / "bin/rustc").is_file():
        raise ValueError("expected a local Rust toolchain")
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


def controls(tasks):
    for task in tasks.values():
        for profile in PROFILES:
            for skill, field in (("intact", "source"), ("broken", "broken")):
                yield dict(model="reference", profile=profile, id=task["id"], skill=skill,
                           finish="stop", text=task[field][profile])


def reviewed(path, digest, tasks):
    data = path.read_bytes()
    if sha256(data).hexdigest() != digest:
        raise ValueError("reviewed journal SHA-256 mismatch")
    rows, seen = [], set()
    for line in data.splitlines():
        row = json.loads(line)
        key = (row["model"], row["id"], row["profile"], row["skill"])
        if (key in seen or row["id"] not in tasks or row["profile"] not in PROFILES
                or row["skill"] not in ("read", "write", "repair")
                or not all(isinstance(row[k], str) for k in ("model", "finish", "text"))):
            raise ValueError("duplicate or invalid journal row")
        seen.add(key)
        if row["skill"] != "read":
            rows.append(row)
    if not rows:
        raise ValueError("no writing or repair rows in the reviewed journal")
    return rows


def replay(command, task, row):
    profile = row["profile"]
    code = clean(row["text"])
    header = task["header"][profile]
    matches = code.partition("\n")[0] == header
    reason, targets = None, {}
    if row["finish"] != "stop":
        reason = "unfinished"
    elif not matches:
        reason = "header"
    elif len(code.encode()) > 8192:
        reason = "size"
    else:
        payload = dict(profile=profile, header=header, source=code,
                       inputs=[values for values, _ in task["cases"]])
        # Failure to create or maintain isolation must abort the experiment.
        raw = subprocess.check_output(command, input=json.dumps(payload).encode(), timeout=75,
                                      env={"PATH": "/usr/bin:/bin"})
        result = json.loads(raw)
        reason, targets = result["reason"], result["targets"]
    built = bool(targets) and all(t["build_status"] == 0 for t in targets.values())
    expected = [f"{n}\n" for _, n in task["cases"]]
    outputs = [t["stdout"].splitlines(keepends=True) for t in targets.values()]
    success = built and all(t["status"] == 0 for t in targets.values())
    passed = sum(all(i < len(out) and out[i] == want for out in outputs)
                 for i, want in enumerate(expected)) if success else 0
    report = {k: row[k] for k in ("model", "profile", "id", "skill", "finish")}
    report.update(source_sha256=sha256(code.encode()).hexdigest(), header_match=matches,
                  eligible=reason is None, reason=reason, targets=targets, built=built,
                  passed=passed, behavior=success and all(out == expected for out in outputs),
                  disagreement="wasi" in targets and targets["native"] != targets["wasi"])
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, required=True)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--references", action="store_true")
    mode.add_argument("--reviewed", type=Path, help="Exact journal inspected before offline replay")
    parser.add_argument("--sha256", help="SHA-256 of that reviewed journal, required with --reviewed")
    args = parser.parse_args()
    if "CI" in os.environ or "GITHUB_ACTIONS" in os.environ:
        parser.error("offline replay is disabled in CI")
    if (args.reviewed is None) != (args.sha256 is None):
        parser.error("use --reviewed and --sha256 together")
    raw = (HERE / "tasks.json").read_bytes()
    if sha256(raw).hexdigest() != json.loads((HERE / "protocol.json").read_bytes())["tasks_sha256"]:
        parser.error("the task fixtures differ from the frozen protocol")
    items = json.loads(raw)
    tasks = {t["id"]: t for t in items}
    if not tasks or len(tasks) != len(items):
        parser.error("missing or duplicate task IDs")
    for task in tasks.values():
        if len(task["cases"]) != 5 or any(
                type(n) is not int or not 0 <= n < 2**32
                for values, want in task["cases"] for n in [*values, want]):
            parser.error("expected five integer cases per task")
    rows = controls(tasks) if args.references else reviewed(args.reviewed, args.sha256, tasks)
    command = sandbox(args.blasto)
    failed = False
    for row in rows:
        result = replay(command, tasks[row["id"]], row)
        print(json.dumps(result), flush=True)
        if args.references and (not result["built"] or result["disagreement"]
                                or any(t["status"] != 0 for t in result["targets"].values())
                                or result["behavior"] != (row["skill"] == "intact")):
            failed = True
    if failed:
        raise SystemExit("one or more controls failed")


if __name__ == "__main__":
    main()
