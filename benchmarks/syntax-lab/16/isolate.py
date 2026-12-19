"""Run one reviewed candidate per disposable local Docker container."""

import inspect
import json
import os
import signal
import subprocess
import tempfile
from pathlib import Path


def _worker():
    # This function is sent as source to the offline Python interpreter.
    import json
    import os
    import resource
    import signal
    import subprocess
    import sys
    import tempfile
    from pathlib import Path

    def limit():
        resource.setrlimit(resource.RLIMIT_AS, (1536 << 20,) * 2)
        resource.setrlimit(resource.RLIMIT_NPROC, (48, 48))
        resource.setrlimit(resource.RLIMIT_CPU, (seconds,) * 2)
        resource.setrlimit(resource.RLIMIT_FSIZE, ((16 << 20) if building else 65537,) * 2)

    def execute(command, uid):
        with tempfile.TemporaryFile() as stdout, tempfile.TemporaryFile() as stderr:
            child = subprocess.Popen(
                command, stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
                env={"PATH": os.environ["PATH"], "HOME": "/tmp", "LANG": "C.UTF-8",
                     "NODE_OPTIONS": "--disable-wasm-trap-handler --max-old-space-size=192"},
                user=uid, group=uid, extra_groups=(), umask=0o022,
                preexec_fn=limit, start_new_session=True,
            )
            try:
                status = child.wait(timeout=seconds)
            except subprocess.TimeoutExpired:
                status = 124
            finally:
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                child.wait()
            out, err = (os.pread(stream.fileno(), 65537, 0) for stream in (stdout, stderr))
            if max(len(out), len(err)) > 65536:
                return dict(status=125, out="", err="output limit exceeded")
            try:
                return dict(status=status, out=out.decode(), err=err.decode())
            except UnicodeDecodeError:
                return dict(status=125, out="", err="invalid UTF-8")

    data = json.load(sys.stdin)
    for name, contents in data["files"].items():
        if not name or name in (".", "..") or Path(name).name != name:
            raise ValueError("expected plain file name")
        with open(name, "x", encoding="utf-8") as file:
            file.write(contents)
        os.chmod(name, 0o444)
    results = {"builds": [], "runs": []}
    # The worker owns the sticky tmpfs and all sources. Only the compiler
    # group can create build products. Each execution gets a separate UID.
    for phase in results:
        building = phase == "builds"
        seconds = 15 if building else 3
        for index, command in enumerate(data[phase]):
            result = execute(command, 10001 if building else 10002 + index)
            results[phase].append(result)
            if building and result["status"] != 0:
                break
        if building and any(row["status"] for row in results[phase]):
            break
    json.dump(results, sys.stdout)


def run(files, builds, runs):
    """Only trusted argument lists. Inspect all candidate sources before calling."""
    with tempfile.TemporaryDirectory() as directory:
        # Prevent Docker from passing configured credentials or HTTP proxies.
        docker = ["docker", "--config", directory, "--host=unix:///var/run/docker.sock"]
        env = {"PATH": os.environ["PATH"], "HOME": directory}
        cid = Path(directory, "cid")
        command = docker + [
            "run", "--rm", "-i", "--pull=never", "--cidfile", str(cid),
            "--network=none", "--ipc=none", "--read-only", "--security-opt=no-new-privileges",
            "--cap-drop=ALL", "--cap-add=SETUID", "--cap-add=SETGID", "--cap-add=KILL",
            "--ulimit=nofile=128", "--ulimit=core=0",
            "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=64m,mode=1775,gid=10001",
            "--mount=type=volume,source=blasto-syntax16-v1,target=/usr,readonly,volume-nocopy",
            "--workdir=/tmp", "--env=PATH=/usr/tools/bin:/usr/tools/typescript/bin:/usr/local/bin:/usr/bin",
            "blasto-syntax16:v1", "python3", "-I", "-c",
            inspect.getsource(_worker) + "\n_worker()",
        ]
        try:
            result = subprocess.run(
                command, env=env, check=True, stdout=subprocess.PIPE,
                input=json.dumps(dict(files=files, builds=builds, runs=runs)).encode(),
                timeout=15 + 15 * len(builds) + 3 * len(runs),
            )
        except subprocess.TimeoutExpired:
            if cid.exists() and cid.read_text().strip():
                subprocess.run(docker + ["rm", "-f", cid.read_text().strip()],
                               env=env, timeout=10, check=False)
            raise
        return json.loads(result.stdout)
