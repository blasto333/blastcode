"""Run a single manually reviewed program in fresh offline bubblewrap namespaces.

Linux x86_64 with Debian's merged /usr, GCC, rustc (including wasm32-wasip1),
Node 22+ and unprivileged user namespaces. No fallback to host execution.
"""

import ctypes
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

WASI = Path(__file__).resolve().parents[3] / "tests/wasi.mjs"
LIMIT = 64 * 1024


def _box(mounts, command, *, build=False, artifact=None):
    # Only compiler steps get a toolchain. Each invocation has fresh, bounded
    # scratch space, no host write mounts, no shared network or inherited env.
    # Some container init processes never reap Bubblewrap's orphaned
    # namespace helpers. Adopt them here in this single-process driver.
    if ctypes.CDLL(None).prctl(36, 1, 0, 0, 0):  # Linux PR_SET_CHILD_SUBREAPER
        raise RuntimeError("cannot supervise child processes")
    seconds = 20 if build else 3
    argv = [
        "/usr/bin/prlimit", f"--cpu={seconds}", "--core=0", "--nofile=128",
        "--nproc=768", f"--as={(3072 if build or command[0] == '/node' else 512) << 20}",
        f"--fsize={16 << 20 if build else LIMIT}", "--",
        "/usr/bin/bwrap", "--unshare-all", "--unshare-user", "--disable-userns",
        "--new-session", "--die-with-parent", "--clearenv", "--cap-drop", "ALL",
        "--ro-bind", "/usr/lib", "/usr/lib", "--ro-bind", "/usr/lib64", "/usr/lib64",
        "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
        "--size", str((128 if build else 8) << 20), "--tmpfs", "/tmp", "--chdir", "/tmp",
        "--setenv", "HOME", "/tmp", "--setenv", "PATH", "/bin:/usr/bin:/rust/bin",
        *mounts, "--remount-ro", "/", "--", *command,
    ]
    # Regular output files enforce RLIMIT_FSIZE even for a program with an
    # infinite print loop. A build exports its binary through stdout only.
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        try:
            code = subprocess.run(argv, env={}, cwd="/", stdin=subprocess.DEVNULL,
                                  stdout=out, stderr=err, timeout=seconds + 2).returncode
        except subprocess.TimeoutExpired:
            return dict(code=124, out="", err="wall timeout")
        finally:
            try:
                while os.waitpid(-1, os.WNOHANG)[0]:
                    pass
            except ChildProcessError:
                pass
        err.seek(0)
        errors = err.read(LIMIT + 1)
        if errors.startswith(b"bwrap:"):
            raise RuntimeError(errors.decode(errors="replace"))
        out.seek(0)
        if artifact is not None and not code:
            with artifact.open("xb") as dest:
                shutil.copyfileobj(out, dest)
            artifact.chmod(0o500)
        output = out.read(LIMIT + 1)
        if max(len(errors), len(output)) > LIMIT:
            return dict(code=125, out="", err="output limit")
        return dict(code=code, out=output.decode(errors="replace"),
                    err=errors.decode(errors="replace"))


def evaluate(blasto, source, inputs=((),), *, reviewed=False):
    """Call only after inspection. inputs contains one argv list per case."""
    if reviewed is not True:
        raise ValueError("inspect the proposed source before checking or running it")
    if len(source.encode()) > LIMIT:
        raise ValueError("source limit exceeded")
    sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True,
                                      timeout=5).strip()
    node = Path(shutil.which("node")).resolve(strict=True)
    inputs = list(inputs)
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        program = work / "main.blasto"
        program.write_text(source, encoding="utf-8")
        runner = work / "wasi.mjs"
        shutil.copyfile(WASI, runner)
        # The trap handler normally reserves more virtual space than allowed.
        # Use explicit WASM bounds checks, including during blasto test.
        wrapper = work / "node"
        wrapper.write_text('#!/bin/sh\nexec /node --disable-wasm-trap-handler '
                           '--max-old-space-size=128 "$@"\n')
        wrapper.chmod(0o500)
        compiler = [
            "--proc", "/proc", "--dev", "/dev", "--ro-bind", "/usr/bin", "/usr/bin",
            "--ro-bind", "/usr/libexec", "/usr/libexec", "--symlink", "/usr/bin/gcc", "/bin/cc",
            "--symlink", "/usr/bin/sh", "/bin/sh", "--ro-bind", sysroot, "/rust",
            "--ro-bind", Path(blasto).resolve(strict=True), "/blasto",
            "--ro-bind", program, "/main.blasto",
        ]
        report = {}
        for verb in ("check", "doc"):
            report[verb] = _box(compiler, ["/blasto", verb, "/main.blasto", "--json"],
                                build=True)
            if verb == "check" and report[verb]["code"]:
                return report

        for name, target in (("native", []), ("wasi", ["--target", "wasm32-wasip1"])):
            artifact = work / name
            # Constant script. No model text or saved inputs are shell code.
            command = ["/bin/sh", "-ec",
                       '/blasto build /main.blasto -o /tmp/app "$@" >/dev/null; cat /tmp/app',
                       "build", *target]
            result = _box(compiler, command, build=True, artifact=artifact)
            report[name] = result
            result["runs"] = []
            if result["code"]:
                continue
            runtime = ["--ro-bind", artifact, "/app"]
            command = ["/app"]
            if target:
                runtime.extend(["--ro-bind", node, "/node", "--ro-bind", runner, "/wasi.mjs"])
                command = ["/node", "--disable-wasm-trap-handler", "--max-old-space-size=128",
                           "--no-warnings", "/wasi.mjs", "/app"]
            result["runs"] = [_box(runtime, [*command, *args]) for args in inputs]

            if "test" in source:
                mounts = compiler + ["--ro-bind", node, "/node", "--ro-bind", wrapper, "/bin/node"]
                test = _box(mounts, ["/blasto", "test", "/main.blasto", "--json", *target],
                            build=True)
                if not (test["code"] and test["out"] and
                        json.loads(test["out"]).get("code") == "no_tests"):
                    report[f"test_{name}"] = test
        return report
