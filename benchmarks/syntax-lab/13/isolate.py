"""Run one reviewed program offline on Debian x86-64. Never mount the checkout."""

import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile

WASI = Path(__file__).resolve().parents[3] / "tests/wasi.mjs"


def _bind(file, destination):
    return ["--ro-bind", str(Path(file).resolve(strict=True)), destination]


def _run(mounts, command, *, timeout=20):
    # Even a single input gets a fresh namespace. The compiler alone can export
    # files to a new, empty directory. No writable host mounts during execution.
    args = [
        "/usr/bin/bwrap", "--unshare-all", "--unshare-user", "--disable-userns",
        "--die-with-parent", "--new-session", "--cap-drop", "ALL", "--clearenv",
        "--setenv", "PATH", "/tools:/rust/bin:/usr/bin", "--setenv", "HOME", "/tmp",
        "--dev", "/dev", "--proc", "/proc", "--size", str(256 << 20), "--tmpfs", "/tmp",
        "--chdir", "/tmp", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
        "--ro-bind", "/usr/lib64", "/usr/lib64",
        "--ro-bind", "/usr/lib/x86_64-linux-gnu", "/usr/lib/x86_64-linux-gnu",
        *_bind("/usr/bin/prlimit", "/usr/bin/prlimit"), *mounts, "--remount-ro", "/",
        "--", "/usr/bin/prlimit", "--as=3221225472", "--nproc=256", "--cpu=15",
        "--fsize=33554432", "--core=0", "--nofile=128", "--", *command,
    ]
    # Regular files respect RLIMIT_FSIZE even for a program that never stops printing.
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        try:
            p = subprocess.run(args, env={}, stdin=subprocess.DEVNULL, stdout=out, stderr=err,
                               timeout=timeout)
        except subprocess.TimeoutExpired:
            return {"status": 124, "stdout": "", "stderr": "timeout"}
        out.seek(0)
        err.seek(0)
        stdout = out.read(65537)
        stderr = err.read(4096).decode(errors="replace")
        if p.returncode and stderr.startswith(("bwrap:", "prlimit:")):
            raise RuntimeError(stderr)
        if len(stdout) > 65536:
            return {"status": 125, "stdout": "", "stderr": "output limit"}
        return {"status": p.returncode, "stdout": stdout.decode(), "stderr": stderr}


def evaluate(cli, code, inputs, *, reviewed, suggest=False, helper=None):
    """Supply arguments only. Compare stdout and inspect structure outside this worker."""
    if reviewed is not True:
        raise ValueError("Review the source before checking or running it")
    rust = Path(os.environ["RUSTC_SYSROOT"])
    node = _bind(shutil.which("node"), "/tools/node")
    with tempfile.TemporaryDirectory() as directory:
        source = Path(directory) / "main.blasto"
        source.write_bytes(code.encode())
        compiler = [
            *_bind(cli, "/tools/blasto"), *_bind(source, "/main.blasto"), *node,
            *_bind(rust / "bin/rustc", "/rust/bin/rustc"), *_bind(rust / "lib", "/rust/lib"),
            *_bind("/usr/bin/gcc", "/usr/bin/gcc"), "--symlink", "/usr/bin/gcc", "/tools/cc",
            *_bind("/usr/bin/ld", "/usr/bin/ld"), *_bind("/usr/bin/as", "/usr/bin/as"),
            *_bind("/usr/lib/gcc", "/usr/lib/gcc"), *_bind("/usr/libexec/gcc", "/usr/libexec/gcc"),
        ]

        def report(command, *options):
            result = _run(compiler, ["blasto", command, "/main.blasto", "--json", *options])
            if result["status"] not in (0, 1) or not result["stdout"]:
                raise RuntimeError(result)
            data = json.loads(result["stdout"])
            if data["ok"] != (result["status"] == 0):
                raise RuntimeError(result)
            return data

        # check --suggest only proposes edits when the original check fails.
        check = report("check", *(["--suggest"] if suggest else []))
        targets = {t: {"build": False, "tests": None, "runs": []} for t in ("native", "wasi")}
        result = {"check": check, "doc": None, "affected": None, **targets}
        if not check["ok"]:
            return result
        result["doc"] = report("doc")
        if helper:
            result["affected"] = report("doc", "--affected", helper)
        for name, target in targets.items():
            wasm = name == "wasi"
            flags = ["--target", "wasm32-wasip1"] if wasm else []
            out = Path(directory) / name
            out.mkdir()
            build = _run([*compiler, "--bind", str(out), "/out"],
                         ["blasto", "build", "/main.blasto", *flags, "-o", "/out/program"])
            if build["status"]:
                target["error"] = build["stderr"]
                continue
            program = out / "program"
            if not stat.S_ISREG(program.lstat().st_mode):
                raise RuntimeError("Expected a regular compiler artifact")
            target["build"] = True
            tests = report("test", *flags)
            if tests.get("code") != "no_tests":
                target["tests"] = tests["ok"]
            runtime = _bind(program, "/program")
            command = ["/program"]
            if wasm:
                runtime += node + _bind(WASI, "/wasi.mjs")
                command = ["node", "--no-warnings", "--disable-wasm-trap-handler",
                           "/wasi.mjs", "/program"]
            target["runs"] = [_run(runtime, [*command, *args], timeout=5) for args in inputs]
        return result
