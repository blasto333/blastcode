"""One reviewed source per local, offline, disposable Linux container.

Use Debian 13 x86-64 with GCC 14, Node 24.22.3, and rustup's 1.88.0
toolchain (including wasm32-wasip1). Pre-pull IMAGE before running.
"""
import base64
import contextlib
import json
import os
from pathlib import Path
import select
import shutil
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
IMAGE = "busybox:1.37.0-musl@sha256:ab3c17bffe320906cb217e1ef8d840a2c188a4a133b53216f6f10acb6360981d"


def _linker(stage):
    # Stage only linker tools, objects and runtime libraries, never host directories.
    # Preserve Debian's lookup paths and dereference symlinks into the private copy.
    files = {
        "bin": "cc ld",
        "lib64": "ld-linux-x86-64.so.2",
        "libexec/gcc/x86_64-linux-gnu/14": "collect2 liblto_plugin.so lto-wrapper",
        "lib/gcc/x86_64-linux-gnu/14": "crtbeginS.o crtendS.o libgcc.a libgcc_s.so liblto_plugin.so",
        "lib/x86_64-linux-gnu": """
            Scrt1.o crti.o crtn.o libc.so libc.so.6 libc_nonshared.a libdl.a libdl.so.2
            libpthread.a libpthread.so.0 librt.a librt.so.1 libm.so libm.so.6 libmvec.so.1
            libutil.a libz.so.1 libzstd.so.1 libgcc_s.so.1 libstdc++.so.6
            libbfd-2.44-system.so libctf.so.0 libjansson.so.4 libsframe.so.1
        """,
    }
    for folder, names in files.items():
        dest = stage / folder
        dest.mkdir(parents=True)
        for name in names.split():
            shutil.copy(Path("/usr") / folder / name, dest / name)


def _command(cli, private):
    rustup = Path(os.environ.get("RUSTUP_HOME", Path.home() / ".rustup"))
    rust = rustup / "toolchains/1.88.0-x86_64-unknown-linux-gnu"
    if not (rust / "bin/rustc").is_file() or not (rust / "lib/rustlib/wasm32-wasip1/lib").is_dir():
        raise RuntimeError("Missing Rust 1.88.0 or WASI target")
    node = shutil.which("node")
    if not node:
        raise RuntimeError("Missing Node")
    stage = private / "usr"
    _linker(stage)
    mounts = {
        "/usr": stage, "/lib64": stage / "lib64",
        "/lib/x86_64-linux-gnu": stage / "lib/x86_64-linux-gnu",
        "/toolchain": rust, "/node": Path(node),
    }
    # Copy individual trusted files out of the checkout. No repository mounts.
    for name, path in [("blasto", Path(cli)), ("wasi.mjs", HERE.parents[2] / "tests/wasi.mjs"),
                       ("worker.cjs", HERE / "worker.cjs")]:
        if not path.is_file():
            raise ValueError(f"Expected a regular file for {name}")
        mounts["/" + name] = shutil.copy(path, private / name)
    cmd = ["docker", "--config", str(private), "--host=unix:///var/run/docker.sock",
           "run", "--rm", "--init", "--interactive", "--pull=never",
           "--network=none", "--read-only", "--user=1000:1000", "--cap-drop=ALL",
           "--security-opt=no-new-privileges", "--cgroupns=private",
           "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=256m,mode=1777", "--workdir=/tmp",
           "--ulimit=cpu=15:15", "--ulimit=nproc=128:128", "--ulimit=nofile=128:128",
           "--ulimit=fsize=33554432:33554432", "--ulimit=core=0:0"]
    for target, path in mounts.items():
        path = path.resolve(strict=True)
        if any(c in str(path) for c in ',"\r\n'):
            raise ValueError("Unsafe Docker mount path")
        cmd.extend(["--mount", f"type=bind,source={path},target={target},readonly"])
    # Hard per-process limits work with rootless Docker without cgroup delegation.
    return cmd + ["--entrypoint=/bin/sh", IMAGE, "-c",
                  "ulimit -v 2097152 && exec timeout -k 2 120 /node /worker.cjs"]


def _receive(proc, seconds):
    deadline = time.monotonic() + seconds
    limit = 3 * 1024 * 1024
    data = bytearray()
    while len(data) < limit:
        remaining = deadline - time.monotonic()
        if remaining <= 0 or not select.select([proc.stdout], [], [], remaining)[0]:
            raise subprocess.TimeoutExpired("isolated worker", seconds)
        chunk = os.read(proc.stdout.fileno(), min(65536, limit - len(data)))
        if not chunk:
            raise RuntimeError("Offline worker exited before responding")
        data.extend(chunk)
        if data.endswith(b"\n"):
            return json.loads(data)
    raise RuntimeError("Oversize worker response")


@contextlib.contextmanager
def sandbox(cli, source):
    """Send only trusted references or inspected copies. No host execution fallback."""
    if len(source.encode()) > 256 * 1024:
        raise ValueError("Oversize source")
    with tempfile.TemporaryDirectory() as tmp:
        cmd = _command(cli, Path(tmp))
        env = {"PATH": os.environ["PATH"], "HOME": tmp}
        with subprocess.Popen(cmd, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
            def send(data):
                proc.stdin.write(json.dumps(data).encode() + b"\n")
                proc.stdin.flush()

            def run(*args):
                send(args)
                row = _receive(proc, 25)
                return subprocess.CompletedProcess(
                    args, row["status"],
                    base64.b64decode(row["stdout"], validate=True),
                    base64.b64decode(row["stderr"], validate=True))

            try:
                if _receive(proc, 30) != "ready":
                    raise RuntimeError("Isolation check failed")
                send(source)
                yield run
            finally:
                proc.stdin.close()
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()  # Container has its own hard timeout and automatic cleanup.
                    raise
            if proc.returncode:
                raise RuntimeError("Offline worker failed")
