"""Run reviewed copies in fresh local Docker processes. Never run replies on the host."""
import argparse
import atexit
from functools import cache
import inspect
import json
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile
from threading import Lock

DOCKER = ["docker", "--host=unix:///var/run/docker.sock"]
IMAGE = "blasto-syntax-08:local"


def prepare(blasto):
    """Pack just the installed tools and the trusted WASI runner on Debian x86-64."""
    def output(*args):
        return subprocess.check_output(args, text=True).strip()

    rust = Path(output("rustc", "--print", "sysroot"))
    gcc = Path(output("cc", "-print-libgcc-file-name")).parent
    libs = Path("/usr/lib/x86_64-linux-gnu")
    files = {"/usr/bin/blasto": blasto, "/usr/bin/node": shutil.which("node"),
             "/rust/bin/rustc": rust / "bin/rustc", "/rust/lib": rust / "lib",
             "/wasi.mjs": Path(__file__).resolve().parents[3] / "tests/wasi.mjs"}
    for f in ("/usr/bin/python3", output("cc", "-print-prog-name=collect2"),
              output("cc", "-print-prog-name=lto-wrapper"), "/usr/bin/cc", "/usr/bin/ld"):
        files[f] = f
    for f in list(files.values()):
        if Path(f).is_dir() or str(f).endswith(".mjs"):
            continue
        for lib in re.findall(r"\s(/(?:usr/)?lib\S*) \(", output("ldd", f)):
            files[lib] = lib
    # ld also needs start files, linker scripts and archives absent from ldd.
    link = ["libc.so", "libc_nonshared.a", "libm.so", "libdl.a", "libpthread.a", "librt.a", "libutil.a"]
    for path in [gcc, Path("/usr/lib") / Path("/usr/bin/python3").resolve().name,
                 "/lib/x86_64-linux-gnu/libmvec.so.1", *libs.glob("*crt*.o"), *(libs / f for f in link)]:
        files[str(path)] = path

    def permissions(info):
        info.uid = info.gid = 0
        info.uname = info.gname = ""
        info.mode = 0o755 if info.isdir() or info.mode & 0o100 else 0o644
        return info

    with tempfile.TemporaryFile() as archive:
        with tarfile.open(fileobj=archive, mode="w", dereference=True) as tar:
            for dest, src in files.items():
                tar.add(src, arcname=dest, filter=permissions)
        archive.seek(0)
        subprocess.run([*DOCKER, "image", "import", "-", IMAGE], stdin=archive, check=True)


def worker(source, inputs):
    # Sent as fixed code, separate from the JSON data. Called only inside Docker.
    import json
    import os
    from pathlib import Path
    import resource
    import subprocess
    import tempfile

    status = Path("/proc/self/status").read_text().splitlines()
    if (os.getuid() != 10001 or "NoNewPrivs:\t1" not in status
            or "CapEff:\t0000000000000000" not in status
            or Path("/workspace").exists() or Path("/var/run/docker.sock").exists()
            or os.listdir("/sys/class/net") != ["lo"]
            or not os.statvfs("/").f_flag & os.ST_RDONLY or os.listdir("/tmp")):
        raise RuntimeError("missing container isolation")
    resource.setrlimit(resource.RLIMIT_AS, (2 << 30, 2 << 30))
    env = {"PATH": "/rust/bin:/usr/bin", "HOME": "/tmp"}
    path = "main.blasto"
    Path(path).write_bytes(source.encode())

    def run(*cmd, timeout=15):
        with tempfile.TemporaryFile() as stdout, tempfile.TemporaryFile() as stderr:
            try:
                result = subprocess.run(cmd, stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
                                        env=env, timeout=timeout)
            except subprocess.TimeoutExpired:
                return [124, ""]
            if stdout.tell() > 65536:
                return [125, ""]
            stdout.seek(0)
            try:
                return [result.returncode, stdout.read().decode()]
            except UnicodeDecodeError:
                return [126, ""]

    flags = ["--suggest"] if inputs is None else []
    status, data = run("blasto", "check", path, "--json", *flags)
    row = dict(compiled=False, inline_tests=False, functions=[], native=[], wasi=[])
    if status in (124, 125, 126):
        return [] if inputs is None else dict(row, error="check limit")
    check = json.loads(data)
    if status and check["code"] not in ("parse", "compile"):
        raise RuntimeError(check)
    if inputs is None:
        return check.get("edits", [])
    if status:
        return dict(row, error=check["code"])
    row["functions"] = json.loads(run("blasto", "doc", path, "--json")[1])["functions"]
    return _targets(run, path, inputs, row)


def _targets(run, path, inputs, row):
    tests = True
    for key, target, dest, cmd in [
        ("native", [], "app", ["./app"]),
        ("wasi", ["--target", "wasm32-wasip1"], "app.wasm",
         ["node", "--no-warnings", "--disable-wasm-trap-handler", "/wasi.mjs", "app.wasm"])
    ]:
        if run("blasto", "build", path, *target, "-o", dest)[0]:
            return dict(row, error="build " + key)
        test, data = run("blasto", "test", path, "--json", *target)
        tests &= test == 0 or (test == 1 and json.loads(data).get("code") == "no_tests")
        row[key] = [run(*cmd, *args, timeout=3) for args in inputs]
    return dict(row, compiled=True, inline_tests=tests)


@cache
def _container():
    # Reuse only a read-only image and container definition. Docker discards
    # the tmpfs at each stop, including between a reply and its suggestion.
    # Clear Docker's automatic proxy settings even when the client supplies them.
    clear = [part for key in ("http", "https", "all", "no", "ftp")
             for k in (key + "_proxy", key.upper() + "_PROXY") for part in ("--env", k + "=")]
    code = (inspect.getsource(worker) + inspect.getsource(_targets)
            + "\nimport sys, json\nprint(json.dumps(worker(*json.load(sys.stdin))))")
    cmd = [*DOCKER, "create", "-i", "--pull=never", "--log-driver=none",
           "--network=none", "--read-only", "--tmpfs=/tmp:exec,size=256m,mode=1777", "-w", "/tmp",
           "--user=10001:10001", "--cap-drop=ALL", "--security-opt=no-new-privileges",
           "--ulimit=cpu=20", "--ulimit=nproc=128", "--ulimit=nofile=128", "--ulimit=core=0",
           "--ulimit=fsize=33554432", *clear, IMAGE, "/usr/bin/python3", "-IS", "-c", code]
    cid = subprocess.check_output(cmd, text=True, timeout=120).strip()
    atexit.register(subprocess.run, [*DOCKER, "rm", "-f", cid], stdout=subprocess.DEVNULL, timeout=60)
    return cid


_LOCK = Lock()


def _docker(source, inputs):
    with _LOCK:
        cid = _container()
        try:
            output = subprocess.check_output([*DOCKER, "start", "-ai", cid], timeout=60,
                                             input=json.dumps([source, inputs]).encode())
        except subprocess.TimeoutExpired:
            subprocess.run([*DOCKER, "kill", cid], timeout=10)
            raise
    return json.loads(output)


def suggest(source):
    """One set of compiler edits. No model, no application."""
    return _docker(source, None)


def evaluate(source, cases):
    """Return both sets of outputs. The expected answers stay outside the container."""
    row = _docker(source, [args for args, _ in cases])
    row["passed"] = sum(n == w == [0, want + "\n"]
                        for n, w, (_, want) in zip(row["native"], row["wasi"], cases))
    return row


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--prepare", type=Path, required=True, metavar="BLASTO")
    prepare(parser.parse_args().prepare)
