"""Linux-only, disposable bubblewrap runner. Inspect sources before calling evaluate."""
import ctypes
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def _run(args, binds, *, work=None):
    # The only host writes are the compiler's fresh output directory and bounded
    # stdout/stderr. Each invocation gets separate PID, mount and network namespaces.
    # Reap the helper processes that bubblewrap detaches. PID 1 on some
    # cloud hosts does not reap them and RLIMIT_NPROC counts the whole UID.
    if ctypes.CDLL(None).prctl(36, 1, 0, 0, 0) != 0:  # PR_SET_CHILD_SUBREAPER
        raise RuntimeError("cannot reap detached processes")
    tool = work is not None
    command = [
        "/usr/bin/prlimit", "--cpu=" + ("20" if tool else "3"),
        "--as=" + str((4 if tool else 2) << 30), "--nofile=128", "--core=0",
        "--nproc=384", "--fsize=" + str(64 << 20 if tool else 128 << 10), "--",
        "/usr/bin/bwrap", "--unshare-all", "--unshare-user", "--disable-userns", "--cap-drop", "ALL",
        "--die-with-parent", "--new-session", "--clearenv", "--setenv", "HOME", "/tmp",
        "--setenv", "PATH", "/rust/bin:/usr/bin", "--dev", "/dev", "--proc", "/proc",
        "--size", str(128 << 20), "--tmpfs", "/tmp",
        "--ro-bind", "/usr/lib/x86_64-linux-gnu", "/usr/lib/x86_64-linux-gnu",
        "--ro-bind", "/usr/lib64", "/usr/lib64", "--symlink", "usr/lib64", "/lib64",
        "--symlink", "usr/lib", "/lib",
    ]
    if tool:
        command += ["--ro-bind", "/usr/bin", "/usr/bin", "--symlink", "usr/bin", "/bin",
                    "--symlink", "/usr/bin/gcc", "/etc/alternatives/cc",
                    "--ro-bind", "/usr/libexec/gcc", "/usr/libexec/gcc",
                    "--ro-bind", "/usr/lib/gcc", "/usr/lib/gcc", "--bind", work, "/work",
                    "--chdir", "/work"]
    for src, dest in binds:
        command += ["--ro-bind", Path(src).resolve(strict=True), dest]
    command += ["--remount-ro", "/", "--", *args]
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        try:
            code = subprocess.run(command, env={}, cwd="/", stdin=subprocess.DEVNULL,
                                  stdout=out, stderr=err, timeout=30 if tool else 5).returncode
        except subprocess.TimeoutExpired:
            return dict(returncode=124, stdout="", stderr="wall timeout")
        finally:
            try:
                while os.waitpid(-1, os.WNOHANG)[0]:
                    pass
            except ChildProcessError:
                pass
        out.seek(0)
        err.seek(0)
        stdout, stderr = out.read(131073), err.read(131073)
        if stderr.startswith((b"bwrap:", b"prlimit:")):
            raise RuntimeError(stderr.decode(errors="replace"))
        if max(len(stdout), len(stderr)) > 131072:
            return dict(returncode=125, stdout="", stderr="output limit")
        return dict(returncode=code, stdout=stdout.decode(errors="surrogateescape"),
                    stderr=stderr.decode(errors="replace"))


def evaluate(source, inputs, cli, rust, wasi):
    """Use explicit trusted CLI, Rust sysroot and tests/wasi.mjs paths. No retries."""
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "main.blasto").write_text(source, encoding="utf-8")
        def compiler(verb, *flags):
            return _run(["/blasto", verb, "main.blasto", *flags],
                        [(cli, "/blasto"), (rust, "/rust")], work=work)

        result = {"check": compiler("check", "--json")}
        if result["check"]["returncode"]:
            return result
        result["doc"] = compiler("doc", "--json")
        for target, flags in [("native", []), ("wasi", ["--target", "wasm32-wasip1"])]:
            name = target + "_build"
            result[name] = compiler("build", *flags, "-o", target)
            if result[name]["returncode"]:
                continue
            artifact = work / target
            if artifact.is_symlink() or not artifact.is_file():
                raise RuntimeError("Expected a regular build artifact")
            binds = [(artifact, "/program")]
            command = ["/program"]
            if target == "wasi":
                binds.extend([(shutil.which("node"), "/node"), (wasi, "/wasi.mjs")])
                command = ["/node", "--no-warnings", "--disable-wasm-trap-handler",
                           "/wasi.mjs", "/program"]
            result[target] = [_run([*command, *args], binds) for args in inputs]
        return result
