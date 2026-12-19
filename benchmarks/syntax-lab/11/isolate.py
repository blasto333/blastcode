"""Disposable Linux namespaces for reviewed sources. Requires Bubblewrap and prlimit."""

from contextlib import contextmanager
from functools import cache
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

WASI = Path(__file__).resolve().parents[3] / "tests/wasi.mjs"
MIB = 1024 ** 2


@cache
def tools():
    # Bind the installed toolchain directly. Never expose a Cargo or rustup home.
    root = subprocess.check_output(
        ["rustc", "--print", "sysroot"], text=True, timeout=10,
        env={**os.environ, "RUSTUP_AUTO_INSTALL": "0"},
    ).strip()
    return Path(root).resolve(strict=True), Path(shutil.which("node")).resolve(strict=True)


def invoke(args, mounts, compiling):
    seconds = 25 if compiling else 5
    file_limit = 32 * MIB if compiling else MIB
    cmd = [
        "prlimit", "--core=0", "--nofile=128", "--nproc=512", f"--cpu={seconds}",
        f"--as={4096*MIB}", f"--data={1536*MIB}", f"--fsize={file_limit}", "--",
        "bwrap", "--unshare-user", "--disable-userns", "--unshare-net",
        "--unshare-ipc", "--unshare-pid", "--as-pid-1", "--unshare-uts", "--cap-drop", "ALL",
        "--new-session", "--die-with-parent", "--clearenv",
        "--setenv", "PATH", "/tools:/rust/bin:/usr/bin", "--setenv", "HOME", "/tmp",
        "--setenv", "LANG", "C.UTF-8", "--proc", "/proc", "--remount-ro", "/proc",
        "--dev", "/dev", "--remount-ro", "/dev", "--size", str(256*MIB), "--tmpfs", "/tmp",
        "--ro-bind", "/usr/lib", "/usr/lib", "--ro-bind", "/usr/lib64", "/usr/lib64",
        "--symlink", "/usr/lib", "/lib", "--symlink", "/usr/lib64", "/lib64",
        *mounts, "--chdir", "/work", "--remount-ro", "/", "--", *args,
    ]
    # File-backed capture bounds both streams even if an answer loops forever.
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        try:
            status = subprocess.run(
                cmd, stdin=subprocess.DEVNULL, stdout=out, stderr=err, cwd="/",
                env={"PATH": "/usr/bin:/bin"}, timeout=seconds + 2,
            ).returncode
        except subprocess.TimeoutExpired:
            return subprocess.CompletedProcess(args, 124, b"", b"timeout")
        out.seek(0)
        err.seek(0)
        stdout, stderr = out.read(MIB + 1), err.read(MIB + 1)
        if max(len(stdout), len(stderr)) >= MIB:
            return subprocess.CompletedProcess(args, 125, b"", b"output limit")
        if status and stderr.startswith((b"bwrap:", b"prlimit:")):
            raise RuntimeError(stderr.decode(errors="replace"))
        return subprocess.CompletedProcess(args, status, stdout, stderr)


@contextmanager
def sandbox(cli, source_text):
    """Yield run(*argv) for one reviewed program. Arguments come from the harness."""
    root, node = tools()
    with tempfile.TemporaryDirectory() as work:
        Path(work, "main.blasto").write_text(source_text, encoding="utf-8")
        shutil.copyfile(WASI, Path(work, "wasi.mjs"))

        def run(*args):
            compiling = args[0] == "blasto"
            # Only the compiler's build command needs to persist artifacts.
            writable = args[:2] == ("blasto", "build")
            mounts = ["--bind" if writable else "--ro-bind", work, "/work"]
            if compiling:
                mounts.extend([
                    "--ro-bind", Path(cli).resolve(strict=True), "/tools/blasto",
                    "--ro-bind", root / "bin/rustc", "/rust/bin/rustc",
                    "--ro-bind", root / "lib", "/rust/lib",
                    "--ro-bind", "/usr/bin/cc", "/usr/bin/cc",
                    "--ro-bind", "/usr/bin/ld", "/usr/bin/ld",
                    "--ro-bind-try", "/usr/libexec/gcc", "/usr/libexec/gcc",
                ])
            if args[0] == "node" or args[:2] == ("blasto", "test"):
                mounts.extend(["--ro-bind", node, "/tools/node"])
            return invoke(args, mounts, compiling)

        yield run
