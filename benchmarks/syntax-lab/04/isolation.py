"""Run reviewed sources in fresh networkless Bubblewrap sandboxes on Debian x86-64."""
import ctypes
import functools
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


@functools.cache
def _rust():
    # Locate rustc outside the sandbox. Never mount rustup or Cargo homes.
    return Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())


def _sandbox(files, command, *, compiler=False):
    # No host directory is writable. /tmp vanishes after each call. The only
    # host outputs are two bounded, initially empty, anonymous regular files.
    limit = 32 << 20 if compiler else 1 << 20
    cpu = 15 if compiler else 3
    args = [
        "/usr/bin/prlimit", f"--cpu={cpu}", "--as=2147483648", "--core=0",
        "--nofile=256", "--nproc=512", f"--fsize={limit}", "--",
        "/usr/bin/bwrap", "--die-with-parent", "--new-session", "--unshare-all",
        "--unshare-user", "--disable-userns", "--assert-userns-disabled",
        "--cap-drop", "ALL", "--clearenv", "--setenv", "PATH", "/tools:/rust/bin:/bin",
        "--proc", "/proc", "--dev", "/dev", "--size", str(128 << 20), "--tmpfs", "/tmp",
        "--chdir", "/tmp", "--symlink", "/usr/lib", "/lib", "--symlink", "/usr/lib64", "/lib64",
        "--ro-bind", "/usr/lib/x86_64-linux-gnu", "/usr/lib/x86_64-linux-gnu",
        "--ro-bind", "/usr/lib64", "/usr/lib64",
    ]
    for destination, source in files.items():
        args.extend(["--ro-bind", Path(source).resolve(strict=True), destination])
    args.extend(["--remount-ro", "/", "--", *command])
    # Some container init processes never reap orphaned namespace helpers.
    # This single-process CLI owns its subprocesses. Adopt the helpers here.
    if ctypes.CDLL(None).prctl(36, 1, 0, 0, 0) != 0:  # PR_SET_CHILD_SUBREAPER
        raise RuntimeError("cannot reap sandbox children")
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        try:
            status = subprocess.run(args, stdin=subprocess.DEVNULL, stdout=out, stderr=err,
                                    env={}, close_fds=True, timeout=cpu * 2)
        finally:
            try:
                while os.waitpid(-1, os.WNOHANG)[0]:
                    pass
            except ChildProcessError:
                pass
        out.seek(0)
        err.seek(0)
        stdout, stderr = out.read(limit), err.read(limit)
    if stderr.startswith((b"bwrap:", b"prlimit:")):
        raise RuntimeError(stderr.decode(errors="replace"))
    return subprocess.CompletedProcess(command, status.returncode, stdout, stderr)


def run(work, *args):
    """Like open-model/score.run, with only one reviewed file mounted per call.

    Supply a fresh directory per source. The harness (never a reply) chooses
    compiler arguments. Pass test case inputs as separate runtime arguments.
    """
    executable, *argv = map(str, args)
    work = Path(work)
    if executable == "node":
        warnings, runner, wasm, *inputs = argv
        if warnings != "--no-warnings" or Path(wasm) != work / "program.wasm":
            raise ValueError("expected tests/wasi.mjs and program.wasm")
        return _sandbox({"/node": shutil.which("node"), "/wasi.mjs": runner, "/program.wasm": wasm},
                        ["/node", warnings, "/wasi.mjs", "/program.wasm", *inputs])
    if Path(executable) == work / "program":
        return _sandbox({"/program": executable}, ["/program", *argv])

    verb, source, *flags = argv
    if verb not in {"build", "check", "doc", "test"} or Path(source) != work / "main.blasto":
        raise ValueError("unexpected compiler invocation")
    files = {
        "/tools/blasto": executable, "/tools/node": shutil.which("node"),
        "/main.blasto": source, "/rust/bin": _rust() / "bin", "/rust/lib": _rust() / "lib",
        "/usr/lib/gcc": "/usr/lib/gcc", "/libexec/gcc": "/usr/libexec/gcc",
        "/bin/cc": "/usr/bin/cc", "/bin/ld": "/usr/bin/ld",
    }
    if verb != "build":
        return _sandbox(files, ["/tools/blasto", verb, "/main.blasto", *flags], compiler=True)

    # The build writes into tmpfs. Copy just the artifact back over stdout.
    index = flags.index("-o")
    dest = Path(flags[index + 1])
    if dest not in {work / "program", work / "program.wasm"}:
        raise ValueError("unexpected build destination")
    del flags[index:index + 2]
    files.update({"/bin/sh": "/bin/sh", "/bin/cat": "/bin/cat"})
    script = 'blasto build /main.blasto "$@" -o /tmp/program >&2 && cat /tmp/program'
    result = _sandbox(files, ["/bin/sh", "-c", script, "build", *flags], compiler=True)
    if result.returncode == 0:
        with dest.open("xb") as output:
            output.write(result.stdout)
        dest.chmod(0o500)
        result.stdout = b""
    return result
