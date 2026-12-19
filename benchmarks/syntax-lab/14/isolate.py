"""Run one reviewed program in a disposable offline Debian x86-64 container."""
import atexit
import functools
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import uuid


@functools.cache
def _tools(blasto):
    """Import only trusted executables, Rust libraries and the existing WASI runner."""
    # As in src/isolate.rs, keep the offline client free of credentials and proxies.
    work = tempfile.TemporaryDirectory(prefix="syntax14-")
    atexit.register(work.cleanup)
    docker = ["docker", "--config", work.name, "--host=unix:///var/run/docker.sock"]
    env = {"PATH": os.environ["PATH"], "HOME": work.name}
    rust = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    wasi = Path(__file__).resolve().parents[3] / "tests/wasi.mjs"
    files = [(blasto, "bin/blasto"), (wasi, "wasi.mjs"), (rust / "bin/rustc", "rust/bin/rustc"),
             (rust / "lib", "rust/lib"), (shutil.which("node"), "bin/node"),
             ("/usr/bin/dash", "bin/sh"), ("/usr/bin/env", "bin/env"),
             ("/usr/bin/cc", "usr/bin/cc"), ("/usr/bin/ld", "usr/bin/ld"),
             ("/lib64/ld-linux-x86-64.so.2", "lib64/ld-linux-x86-64.so.2")]

    def public(info):
        # A private umask on the host should not require running as root inside.
        info.uid = info.gid = 0
        info.mode = 0o755 if info.isdir() or info.mode & 0o111 else 0o644
        return info

    with subprocess.Popen([*docker, "import", "-"], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, env=env) as proc:
        with proc.stdin, tarfile.open(fileobj=proc.stdin, mode="w|") as tar:
            for path, name in files:
                tar.add(Path(path).resolve(strict=True), arcname=name, filter=public)
        image = proc.stdout.read().decode().strip()
        if proc.wait() or not image.startswith("sha256:"):
            raise RuntimeError("Could not import local toolchain")
    atexit.register(subprocess.run, [*docker, "image", "rm", image],
                    stdout=subprocess.DEVNULL, env=env)
    return image, docker, env


# Source and inputs travel as data on stdin. Never splice them into commands.
WORKER = r"""
const fs = require('node:fs')
const { spawnSync } = require('node:child_process')
const { source, cases } = JSON.parse(fs.readFileSync(0, 'utf8'))
fs.writeFileSync('main.blasto', source)
function run(args, timeout = 15000) {
    const p = spawnSync(args[0], args.slice(1), {
        timeout, killSignal: 'SIGKILL', maxBuffer: 65536, encoding: 'utf8',
        stdio: ['ignore', 'pipe', 'pipe']
    })
    return {returncode: p.error || p.signal ? -1 : p.status,
            stdout: p.stdout, stderr: p.error?.code || p.signal || p.stderr}
}
const check = run(['blasto', 'check', 'main.blasto', '--json', '--suggest'])
const result = {check: check.returncode === 0, signature: null, edits: [], diagnostic: null}
for (const key of ['native', 'wasi']) result[key] = {build: false, runs: []}
if (!result.check) {
    const info = JSON.parse(check.stdout)
    result.diagnostic = info.code || 'check'
    result.edits = info.edits || []
} else {
    const doc = run(['blasto', 'doc', 'main.blasto', '--json'])
    const main = JSON.parse(doc.stdout).functions.find(f => f.name === 'main')
    result.signature = main?.signature || null
    for (const key of ['native', 'wasi']) {
        const wasi = key === 'wasi'
        const path = wasi ? './main.wasm' : './main'
        const target = wasi ? ['--target', 'wasm32-wasip1'] : []
        const build = run(['blasto', 'build', 'main.blasto', ...target, '-o', path])
        result[key].build = build.returncode === 0
        if (!result[key].build) {
            result[key].error = build.stderr
            continue
        }
        const runner = wasi ? ['node', '--no-warnings', '--disable-wasm-trap-handler',
                               '--wasm-max-mem-pages=4096', '/wasi.mjs'] : []
        result[key].runs = cases.map(args => run([...runner, path, ...args], 2000))
    }
}
console.log(JSON.stringify(result))
"""


def evaluate(source, cases, blasto):
    """Pass only inspected source without test declarations and lists of argv strings."""
    image, docker, env = _tools(Path(blasto).resolve(strict=True))
    name = "syntax14-" + uuid.uuid4().hex
    args = [*docker, "run", "--pull=never", "--rm", "-i", "--name", name,
            "--network=none", "--read-only", "--cap-drop=ALL", "--user=65534:65534",
            "--security-opt=no-new-privileges", "--workdir=/tmp",
            "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=128m,mode=1777",
            "--ulimit=cpu=15", "--ulimit=nproc=96", "--ulimit=nofile=128",
            "--ulimit=fsize=33554432", "--ulimit=core=0"]
    for dest in ["/usr/lib/x86_64-linux-gnu", "/lib/x86_64-linux-gnu",
                 "/usr/lib/gcc", "/usr/libexec/gcc"]:
        args.extend(["--mount", f"type=bind,src={Path(dest).resolve()},dst={dest},readonly"])
    args.extend([image, "/bin/env", "-i", "PATH=/rust/bin:/bin:/usr/bin", "HOME=/tmp",
                 "/bin/sh", "-ec", 'ulimit -v 2097152 && exec node -e "$1"', "worker", WORKER])
    try:
        run = subprocess.run(args, env=env, input=json.dumps(dict(source=source, cases=cases)),
                             text=True, stdout=subprocess.PIPE, timeout=60, check=True)
        return json.loads(run.stdout)
    except subprocess.TimeoutExpired:
        subprocess.run([*docker, "rm", "-f", name], env=env, timeout=15, check=False)
        raise
