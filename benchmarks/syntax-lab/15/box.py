"""Run one inspected program per offline container. Never executes replies locally."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

IMAGE = "syntax15-tools:local"


def prepare(docker):
    """Import trusted tools only, using the local Debian x86-64 release build."""
    rust = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    gcc = subprocess.check_output(["gcc", "-dumpversion"], text=True).strip()
    arch = "x86_64-linux-gnu"
    tools = {
        "target/release/blasto": "usr/bin/blasto",
        shutil.which("node"): "usr/bin/node",
        rust / "bin/rustc": "rust/bin/rustc",
        "/usr/bin/gcc": "usr/bin/cc",
        "/usr/bin/ld": "usr/bin/ld",
        "/usr/bin/timeout": "usr/bin/timeout",
        "/usr/bin/prlimit": "usr/bin/prlimit",
        "/usr/bin/env": "usr/bin/env",
        f"/usr/libexec/gcc/{arch}/{gcc}/collect2": f"usr/libexec/gcc/{arch}/{gcc}/collect2",
    }
    files = {**tools, rust / "lib": "rust/lib", "tests/wasi.mjs": "wasi.mjs",
             Path(__file__).with_name("worker.cjs"): "worker.cjs"}
    for binary in tools:
        deps = subprocess.check_output(["ldd", binary], text=True)
        for lib in re.findall(r"\s(/(?:usr/)?lib(?:64)?/[^\s]+) \(", deps):
            files[lib] = "usr" + lib if lib.startswith("/lib/") else lib[1:]
    for directory, patterns in (
        (f"/usr/lib/gcc/{arch}/{gcc}", ["crt*.o", "libgcc*", "liblto_plugin.so"]),
        (f"/usr/lib/{arch}", ["*crt*.o", "libc.so", "libc_nonshared.a", "libm.so",
                             "libmvec.so.1", "libdl.a", "libpthread.a", "librt.a", "libutil.a"]),
    ):
        for pattern in patterns:
            for file in Path(directory).glob(pattern):
                files[file] = str(file)[1:]

    def public(info):
        info.uid = info.gid = 0
        info.uname = info.gname = ""
        info.mode = 0o755 if info.isdir() or info.mode & 0o100 else 0o644
        return info

    with tempfile.TemporaryFile() as stream:
        with tarfile.open(fileobj=stream, mode="w", dereference=True) as archive:
            link = tarfile.TarInfo("lib")
            link.type, link.linkname = tarfile.SYMTYPE, "usr/lib"
            archive.addfile(link)
            for path, name in files.items():
                archive.add(path, name, filter=public)
        stream.seek(0)
        subprocess.run([*docker, "image", "import", "-", IMAGE], stdin=stream, check=True, timeout=240)


def run(docker):
    request = json.load(sys.stdin)
    if set(request) != {"source", "args"} or len(json.dumps(request)) > 65536:
        raise ValueError("Send only source and argument lists")
    if not (isinstance(request["source"], str) and isinstance(request["args"], list)
            and all(isinstance(row, list) and all(isinstance(a, str) and "\0" not in a for a in row)
                    for row in request["args"])):
        raise ValueError("Expected a source string and arrays of argument strings")
    # Rootless Docker here lacks delegated cgroups. Use hard process limits.
    flags = ["--ulimit=" + name + "=" + limit + ":" + limit for name, limit in {
        "cpu": "30", "core": "0", "fsize": "16777216",
        "nofile": "128", "nproc": "128"}.items()]
    cmd = [*docker, "run", "--rm", "-i", "--pull=never", "--network=none",
           "--read-only", "--user=65532:65532", "--cap-drop=ALL", "--security-opt=no-new-privileges",
           "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=256m,mode=1777", "--workdir=/tmp",
           *flags, IMAGE, "/usr/bin/env", "-i", "HOME=/tmp", "PATH=/rust/bin:/usr/bin",
           "prlimit", "--as=2147483648", "--", "timeout", "-k", "2s", "90s", "node", "/worker.cjs"]
    subprocess.run(cmd, input=json.dumps(request).encode(), check=True, timeout=105)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as empty:
        # No registry, project mount, inherited Docker context or proxy settings.
        for key in ("DOCKER_HOST", "DOCKER_CONTEXT", "DOCKER_TLS", "DOCKER_TLS_VERIFY", "DOCKER_CERT_PATH"):
            os.environ.pop(key, None)
        client = ["docker", "--config", empty, "--host=unix:///var/run/docker.sock"]
        {"prepare": prepare, "run": run}[sys.argv[1]](client)
