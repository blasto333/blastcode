"""One disposable Linux workspace per reviewed program. Never fall back to host execution."""
from contextlib import contextmanager
import ctypes
from functools import cache
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[3]
MIB = 1024 * 1024


@cache
def _toolchain():
    # Resolve the installed compiler once. Never mount Cargo or rustup homes.
    sysroot = Path(subprocess.check_output(
        ["rustc", "--print", "sysroot"], text=True, timeout=10,
        env={**os.environ, "RUSTUP_AUTO_INSTALL": "0"}).strip()).resolve()
    if sysroot == Path("/") or not (sysroot / "bin/rustc").is_file():
        raise RuntimeError("Expected a standalone Rust toolchain")
    return sysroot


@cache
def _process_limit():
    # RLIMIT_NPROC counts the entire real UID, including other host threads.
    # Allow 64 additional tasks for bwrap, the linker, rustc and Node.
    tasks = 0
    for path in Path("/proc").glob("[0-9]*/status"):
        try:
            fields = dict(line.split(":", 1) for line in path.read_text().splitlines())
            if int(fields["Uid"].split()[0]) == os.getuid():
                tasks += int(fields["Threads"])
        except FileNotFoundError:
            continue
    return tasks + 64


@contextmanager
def _reap():
    # The benchmark is single-process and serial. Adopt the namespace init
    # when bwrap exits, including on timeout, even if PID 1 never reaps it.
    libc = ctypes.CDLL(None, use_errno=True)
    if libc.prctl(36, 1, 0, 0, 0):  # PR_SET_CHILD_SUBREAPER
        raise OSError(ctypes.get_errno(), "cannot adopt sandbox children")
    try:
        yield
    finally:
        try:
            while True:
                os.wait()
        except ChildProcessError:
            pass


class _Box:
    def __init__(self, work, cli):
        self.work = work
        self.cli = cli
        self.node = Path(shutil.which("node")).resolve(strict=True)

    def run(self, program, *args, timeout=None):
        compiling = program == "blasto"
        # Build is the only command that writes an artifact. Each invocation has
        # fresh mount, user, PID, IPC and network namespaces, including tests.
        writable = compiling and args[:1] == ("build",)
        command = [
            "/usr/bin/prlimit", "--cpu=20" if compiling else "--cpu=2", f"--as={4096 * MIB}", f"--data={2048 * MIB}",
            f"--fsize={32 * MIB if compiling else MIB + 1}", "--core=0", "--nofile=128",
            f"--nproc={_process_limit()}", "--",
            "/usr/bin/bwrap", "--unshare-all", "--unshare-user", "--disable-userns",
            "--new-session", "--die-with-parent", "--cap-drop", "ALL", "--clearenv",
            "--setenv", "PATH", "/tools:/rust/bin:/usr/bin", "--setenv", "HOME", "/tmp",
            "--ro-bind", "/usr/lib", "/usr/lib", "--ro-bind", "/usr/lib64", "/usr/lib64",
            "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
            "--ro-bind", self.node, "/tools/node",
            "--proc", "/proc", "--dev", "/dev", "--size", str(256 * MIB), "--tmpfs", "/tmp",
            "--bind" if writable else "--ro-bind", self.work, "/work", "--chdir", "/work",
        ]
        if compiling:
            command += [
                "--ro-bind", "/usr/bin", "/usr/bin", "--symlink", "usr/bin", "/bin",
                "--symlink", "/usr/bin/gcc", "/etc/alternatives/cc",
                "--ro-bind", "/usr/libexec/gcc", "/usr/libexec/gcc",
                "--ro-bind", _toolchain(), "/rust", "--ro-bind", self.cli, "/tools/blasto",
            ]
        command += ["--remount-ro", "/", "--", program, *args]
        # Let RLIMIT_FSIZE bound the capture files, even for a runaway writer.
        with _reap(), tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
            proc = subprocess.run(command, env={}, stdin=subprocess.DEVNULL,
                                  stdout=out, stderr=err, timeout=timeout or (30 if compiling else 5))
            out.seek(0)
            err.seek(0)
            stdout, stderr = out.read(MIB + 1), err.read(MIB + 1)
        if proc.returncode and stderr.startswith((b"bwrap:", b"prlimit:")):
            raise RuntimeError(stderr.decode(errors="replace"))
        if max(len(stdout), len(stderr)) > MIB:
            return subprocess.CompletedProcess((program, *args), 1, b"", b"output limit")
        return subprocess.CompletedProcess((program, *args), proc.returncode, stdout, stderr)


@contextmanager
def Sandbox(source, cli=None):
    """Pass a reviewed source string, then use box.run with paths relative to /work."""
    binary = Path(cli or os.environ.get("BLASTO", ROOT / "target/release/blasto"))
    with tempfile.TemporaryDirectory(prefix="syntax06-") as directory:
        work = Path(directory)
        (work / "main.blasto").write_bytes(source.encode())
        shutil.copyfile(ROOT / "tests/wasi.mjs", work / "wasi.mjs")
        yield _Box(work, binary.resolve(strict=True))
