"""Run one reviewed, lowered program in a fresh offline Docker container.

Prepare on Debian 13 x86-64 with GCC 14 and local Rust 1.88 + wasm32-wasip1.
Use the release CLI built with --locked at 900e0cbce6f309ec62406faf692cfc38e03b9f2a.
Pass the resulting immutable image ID to run_reviewed. No host execution fallback.
"""

import argparse
import hashlib
import inspect
import json
import os
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile


def _docker(work):
    return ["docker", "--config", str(work), "--host=unix:///var/run/docker.sock"]


def _env(work):
    return {"PATH": os.environ["PATH"], "HOME": str(work)}


def prepare(blasto, sysroot, node):
    """Make a local image from trusted binaries only. No Git tree or home mount."""
    wasi = Path(__file__).resolve().parents[3] / "tests" / "wasi.mjs"
    if hashlib.sha256(wasi.read_bytes()).hexdigest() != (
        "3961b7b65541bb3cdcf7cc6e3795c87382a5400624cb5853d52f97ae7f5e54d4"
    ):
        raise ValueError("unexpected WASI runner")
    if not (sysroot / "lib/rustlib/wasm32-wasip1/lib").is_dir():
        raise ValueError("supply a Rust sysroot with wasm32-wasip1")
    # Never archive a project, generic /usr, home, /etc or the cargo cache.
    files = {
        "wasi.mjs": wasi,
        "usr/bin/blasto": blasto, "usr/bin/node": node,
        "usr/bin/cc": Path("/usr/bin/cc"), "usr/bin/ld": Path("/usr/bin/ld"),
        "usr/bin/python3": Path("/usr/bin/python3"),
        "rust/bin/rustc": sysroot / "bin/rustc",
        "lib64/ld-linux-x86-64.so.2": Path("/lib64/ld-linux-x86-64.so.2"),
    }
    lib = Path("/usr/lib/x86_64-linux-gnu")
    for name in (
        "libc.so.6 libgcc_s.so.1 libdl.so.2 libpthread.so.0 libm.so.6 libmvec.so.1 "
        "librt.so.1 libz.so.1 libstdc++.so.6 libexpat.so.1 libbfd-2.44-system.so "
        "libctf.so.0 libjansson.so.4 libzstd.so.1 libsframe.so.1 "
        "libc.so libc_nonshared.a libm.so libdl.a libpthread.a librt.a libutil.a "
        "Scrt1.o crti.o crtn.o"
    ).split():
        files["lib/x86_64-linux-gnu/" + name] = lib / name
    files["usr/lib/x86_64-linux-gnu/libc_nonshared.a"] = lib / "libc_nonshared.a"
    for name in ("collect2", "liblto_plugin.so", "lto-wrapper"):
        key = "usr/libexec/gcc/x86_64-linux-gnu/14/" + name
        files[key] = Path("/") / key
    for directory in ("/usr/lib/python3.13", "/usr/lib/gcc/x86_64-linux-gnu/14", sysroot / "lib"):
        for path in sorted(Path(directory).rglob("*")):
            if path.is_file() and not path.is_symlink() and "__pycache__" not in path.parts:
                name = ("rust/" + str(path.relative_to(sysroot))
                        if path.is_relative_to(sysroot) else str(path.relative_to("/")))
                files[name] = path

    with tempfile.TemporaryDirectory() as work, tempfile.TemporaryFile() as raw:
        with tarfile.open(fileobj=raw, mode="w") as archive:
            for name, path in sorted(files.items()):
                info = tarfile.TarInfo(name)
                info.size = path.stat().st_size
                info.mode = 0o755 if os.access(path, os.X_OK) else 0o644
                with path.open("rb") as stream:
                    archive.addfile(info, stream)
        raw.seek(0)
        return subprocess.check_output([*_docker(work), "import", "-"], env=_env(work),
                                       stdin=raw, timeout=120, text=True).strip()


def _worker():
    """Only invoked inside the container. Output and exit status go to the host scorer."""
    import json
    import os
    from pathlib import Path
    import resource
    import signal
    import subprocess
    import sys
    import tempfile

    if (os.getuid() != 65532 or not os.statvfs("/").f_flag & os.ST_RDONLY
            or os.listdir("/sys/class/net") != ["lo"]
            or set(os.environ) - {"HOSTNAME", "HOME", "PATH", "LC_CTYPE"}):
        raise RuntimeError("unexpected worker environment")
    resource.setrlimit(resource.RLIMIT_AS, (2 << 30, 2 << 30))
    signal.alarm(75)
    env = {"PATH": "/rust/bin:/usr/bin", "HOME": "/tmp", "LANG": "C.UTF-8"}

    def invoke(command, seconds=10):
        # Bound even non-terminating writers with file, tmpfs and wall limits.
        with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
            with subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL,
                                  stdout=out, stderr=err, start_new_session=True) as child:
                try:
                    status = child.wait(timeout=seconds)
                except subprocess.TimeoutExpired:
                    os.killpg(child.pid, signal.SIGKILL)
                    return -1, "timeout"
            out.seek(0)
            data = out.read(65537)
            if len(data) > 65536:
                return -1, "output-limit"
            return status, data.decode("utf-8")

    source, inputs = json.load(sys.stdin)
    Path("task.blasto").write_text(source, encoding="utf-8")
    result = {"check": False, "error": None, "functions": [],
              "native": {"build": False, "runs": []}, "wasi": {"build": False, "runs": []}}
    status, out = invoke(["blasto", "check", "task.blasto", "--json"])
    if status:
        result["error"] = json.loads(out)["code"] if out.startswith("{") else out or "check"
    else:
        result["check"] = True
        status, out = invoke(["blasto", "doc", "task.blasto", "--json"])
        if status:
            raise RuntimeError("could not inspect checked source")
        result["functions"] = json.loads(out)["functions"]
        for key, flags in (("native", []), ("wasi", ["--target", "wasm32-wasip1"])):
            path = "./program" if key == "native" else "./program.wasm"
            status, out = invoke(["blasto", "build", "task.blasto", *flags, "-o", path])
            result[key]["build"] = status == 0
            if status:
                result["error"] = out or "build"
                continue
            command = (["node", "--no-warnings", "--disable-wasm-trap-handler", "/wasi.mjs"]
                       if key == "wasi" else [])
            for args in inputs:
                code, text = invoke([*command, path, *args], 2)
                result[key]["runs"].append({"exit": code, "out": text})
    print(json.dumps(result))


def run_reviewed(source, inputs, *, image):
    """Supply only manually inspected code and argv lists. Keep oracles outside."""
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", image):
        raise ValueError("use the local image ID printed by isolate.py")
    payload = json.dumps([source, inputs]).encode()
    if len(payload) > 65536 or len(inputs) > 16:
        raise ValueError("unexpectedly large request")
    with tempfile.TemporaryDirectory() as work:
        cid = Path(work) / "cid"
        command = [
            *_docker(work), "run", "--rm", "--init", "--interactive", "--pull=never",
            "--cidfile", str(cid), "--network=none", "--read-only", "--user=65532:65532",
            "--cap-drop=ALL", "--security-opt=no-new-privileges", "--log-driver=none",
            "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=128m,mode=1777", "--workdir=/tmp",
            "--ulimit=cpu=15", "--ulimit=nproc=128", "--ulimit=nofile=128",
            "--ulimit=fsize=33554432", "--ulimit=core=0", "--env=HOME=/tmp",
            image, "/usr/bin/python3", "-IB", "-c", inspect.getsource(_worker) + "\n_worker()",
        ]
        try:
            data = subprocess.check_output(command, input=payload, env=_env(work), timeout=90)
            return json.loads(data)
        except BaseException:
            # Docker may outlive its client after interruption. Never target other jobs.
            if cid.exists() and re.fullmatch(r"[0-9a-f]{64}", ident := cid.read_text().strip()):
                subprocess.run([*_docker(work), "rm", "--force", ident], env=_env(work),
                               timeout=10, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            raise


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("blasto", "sysroot", "node"):
        parser.add_argument("--" + arg, type=Path, required=True)
    args = parser.parse_args()
    print(prepare(args.blasto, args.sysroot, args.node))
