"""Build and run a single manually reviewed program in a disposable gVisor sandbox."""

import argparse
import base64
import ctypes
import json
import os
from pathlib import Path
import re
import resource
import signal
import subprocess
import sys
import tempfile


MAX_PAYLOAD = 96 * 1024
MAX_OUTPUT = 24 * 1024
WORKER_ENV = {"PATH": "/toolchain/bin:/usr/bin:/bin", "HOME": "/tmp", "LC_ALL": "C.UTF-8"}
WASI_LAUNCHER = """\
import { readFileSync } from 'node:fs'
import { WASI } from 'node:wasi'
const wasi = new WASI({ version: 'preview1', args: process.argv.slice(2), env: {} })
const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]), wasi.getImportObject())
process.exitCode = wasi.start(instance)
"""


def bound_process(seconds, max_file_bytes):
    limits = {
        resource.RLIMIT_CPU: seconds,
        resource.RLIMIT_AS: 3 * 1024**3,
        resource.RLIMIT_FSIZE: max_file_bytes,
        resource.RLIMIT_NPROC: 48,
        resource.RLIMIT_NOFILE: 64,
        resource.RLIMIT_CORE: 0,
    }
    for kind, cap in limits.items():
        resource.setrlimit(kind, (cap, cap))


def collect(command, seconds=5, max_file_bytes=MAX_OUTPUT + 1):
    with tempfile.TemporaryFile() as stdout, tempfile.TemporaryFile() as stderr:
        with subprocess.Popen(
            command, stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
            env=WORKER_ENV, start_new_session=True,
            preexec_fn=lambda: bound_process(seconds, max_file_bytes),
        ) as process:
            error = None
            try:
                code = process.wait(timeout=seconds + 2)
            except subprocess.TimeoutExpired:
                code = None
                error = "timeout"
            finally:
                # Discard processes inherited from the command, including on timeout.
                try:
                    os.killpg(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                process.wait()
        stdout.seek(0)
        stderr.seek(0)
        out = stdout.read(MAX_OUTPUT + 1)
        err = stderr.read(MAX_OUTPUT + 1)
    if max(len(out), len(err)) > MAX_OUTPUT or code == -signal.SIGXFSZ:
        code = None
        error = "output_limit"
    result = {
        "returncode": code,
        "stdout_b64": base64.b64encode(out[:MAX_OUTPUT]).decode("ascii"),
        "stderr_b64": base64.b64encode(err[:MAX_OUTPUT]).decode("ascii"),
    }
    if error is not None:
        result["error"] = error
    return result


def check_sandbox():
    interfaces = Path("/proc/net/dev").read_text().splitlines()[2:]
    if [line.split(":", 1)[0].strip() for line in interfaces] != ["lo"]:
        raise SystemExit("offline worker requires loopback-only networking")
    status = Path("/proc/self/status").read_text()
    if os.getuid() == 0 or not re.search(r"^CapEff:\s+0+$", status, re.MULTILINE):
        raise SystemExit("offline worker requires an unprivileged uid and no capabilities")
    if ctypes.CDLL(None).prctl(39, 0, 0, 0, 0) != 1:  # Linux PR_GET_NO_NEW_PRIVS
        raise SystemExit("offline worker requires no-new-privileges")
    mounts = {}
    for line in Path("/proc/self/mountinfo").read_text().splitlines():
        options, filesystem = line.split(" - ", 1)
        fields = options.split()
        mounts[fields[4]] = (set(fields[5].split(",")), filesystem.split()[0])
    readonly = ["/", "/blasto", "/node", "/toolchain"]
    readonly.extend(path for path in mounts if path.startswith("/toolchain/"))
    if any(path not in mounts or "ro" not in mounts[path][0] for path in readonly):
        raise SystemExit("offline worker requires a read-only root and tool inputs")
    scratch = os.statvfs("/tmp")
    flags, kind = mounts.get("/tmp", (set(), None))
    if kind != "tmpfs" or "rw" not in flags or not 0 < scratch.f_blocks * scratch.f_frsize <= 128 * 1024**2:
        raise SystemExit("offline worker requires bounded writable scratch space")
    if Path("/workspace").exists() or Path("/var/run/docker.sock").exists():
        raise SystemExit("offline worker must not have host project or Docker access")


def validate_payload(payload):
    source = payload["source"]
    cases = payload["cases"]
    if not isinstance(source, str) or len(source.encode()) > 64 * 1024:
        raise SystemExit("expected at most 64 KiB of source")
    if not isinstance(cases, list) or not 1 <= len(cases) <= 32:
        raise SystemExit("expected one to 32 argument arrays")
    for case in cases:
        if not isinstance(case, list) or any(not isinstance(arg, str) or "\0" in arg for arg in case):
            raise SystemExit("expected argument arrays of strings without NUL bytes")


def worker():
    check_sandbox()
    data = sys.stdin.buffer.read(MAX_PAYLOAD + 1)
    if len(data) > MAX_PAYLOAD:
        raise SystemExit("offline worker payload exceeds limit")
    payload = json.loads(data)
    validate_payload(payload)
    Path("source.blasto").write_bytes(payload["source"].encode())
    Path("wasi.mjs").write_text(WASI_LAUNCHER, encoding="utf-8")

    build_limit = 24 * 1024**2
    report = {"doc": collect(["/blasto", "doc", "source.blasto", "--json"])}
    for name, options, command in (
        ("native", [], ["./native"]),
        ("wasi", ["--target", "wasm32-wasip1"],
         ["/node", "--no-warnings", "--disable-wasm-trap-handler", "--max-old-space-size=128", "wasi.mjs", "wasi"]),
    ):
        build = collect(["/blasto", "build", "source.blasto", "-o", name, *options], 24, build_limit)
        cases = [] if build["returncode"] != 0 else [collect([*command, *args]) for args in payload["cases"]]
        report[name] = {"build": build, "cases": cases}
    print(json.dumps(report, separators=(",", ":")))


def readonly_mount(source, target):
    path = str(source.resolve(strict=True))
    if any(char in path for char in ',"\r\n'):
        raise SystemExit("tool path contains a Docker mount delimiter")
    return ["--mount", f"type=bind,src={path},dst={target},readonly"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reviewed", action="store_true", required=True,
                        help="confirm the source was manually reviewed before running it")
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--cases", type=Path, required=True, help="JSON array of argument arrays only")
    parser.add_argument("--blasto", type=Path, required=True, help="trusted pinned release executable")
    parser.add_argument("--toolchain", type=Path, required=True, help="trusted installed Rust + WASI prefix")
    parser.add_argument("--node", type=Path, required=True, help="trusted Node 24 executable")
    parser.add_argument("--image", required=True, help="trusted local Docker image, by image ID")
    parser.add_argument("--scratch", type=Path, required=True, help="workspace directory for ephemeral Docker config")
    args = parser.parse_args()
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", args.image):
        parser.error("--image must be a local Docker image ID")
    payload = {"source": args.source.read_bytes().decode(), "cases": json.loads(args.cases.read_bytes())}
    validate_payload(payload)
    raw = json.dumps(payload, ensure_ascii=False).encode()
    if len(raw) > MAX_PAYLOAD:
        parser.error("offline worker payload exceeds limit")

    with tempfile.TemporaryDirectory(dir=args.scratch) as work:
        cid_file = Path(work) / "cid"
        docker = ["docker", "--config", work, "--host", "unix:///var/run/docker.sock"]
        env = {"PATH": os.environ["PATH"], "HOME": work}
        command = [
            *docker, "run", "--rm", "--interactive", "--init", "--pull=never", "--runtime=runsc",
            "--cidfile", str(cid_file), "--network=none", "--read-only", "--user=65534:65534",
            "--cap-drop=ALL", "--security-opt=no-new-privileges", "--cgroupns=private",
            "--cpus=1", "--memory=768m", "--memory-swap=768m", "--pids-limit=64", "--shm-size=16m",
            "--tmpfs", "/tmp:rw,exec,nosuid,nodev,size=128m,mode=1777", "--workdir=/tmp",
            *readonly_mount(args.blasto, "/blasto"), *readonly_mount(args.toolchain, "/toolchain"),
            *readonly_mount(args.node, "/node"), "--entrypoint=/usr/bin/env", args.image,
            "-i", *[f"{name}={value}" for name, value in WORKER_ENV.items()],
            "/usr/bin/timeout", "-k", "2s", "90s", "/usr/bin/python3", "-I",
            "-c", Path(__file__).read_text(encoding="utf-8"), "worker",
        ]
        try:
            result = subprocess.run(command, input=raw, capture_output=True, env=env, timeout=105)
        finally:
            if cid_file.exists():
                cid = cid_file.read_text().strip()
                if re.fullmatch(r"[0-9a-f]{64}", cid):
                    subprocess.run([*docker, "rm", "--force", cid], env=env, timeout=5,
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    if result.returncode:
        raise SystemExit(f"offline worker failed ({result.returncode}): "
                         + result.stderr[:4096].decode(errors="replace"))
    if len(result.stdout) > 5 * 1024**2:
        raise SystemExit("offline worker report exceeds limit")
    print(json.dumps(json.loads(result.stdout), ensure_ascii=False))


if __name__ == "__main__":
    if sys.argv[1:] == ["worker"]:
        worker()
    else:
        main()
