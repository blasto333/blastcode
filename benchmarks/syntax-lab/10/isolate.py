"""Run reviewed sources only. Invoke this module once to stage and smoke-test the image."""

import json
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
DOCKER = ["docker", "--host=unix:///var/run/docker.sock"]
IMAGE = "blasto-syntax-10:local"


def measure(source, cases):
    """Start a fresh offline container for each source. Do not pass expected output."""
    payload = json.dumps({"source": source, "inputs": [args for args, _ in cases]})
    # As in src/isolate.rs, use an empty client config at runtime. No automatic
    # proxy variables, credentials, host mounts or image downloads.
    with tempfile.TemporaryDirectory() as config:
        run = subprocess.run([
            *DOCKER, "--config", config, "run", "--rm", "--init", "-i", "--pull=never",
            "--network=none", "--read-only", "--user=65534:65534", "--cap-drop=ALL",
            "--security-opt=no-new-privileges", "--log-driver=none",
            "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=128m,mode=1777",
            "--ulimit=cpu=10:10", "--ulimit=nproc=64:64", "--ulimit=core=0:0",
            "--ulimit=fsize=33554432:33554432", "--ulimit=nofile=128:128", IMAGE,
        ], text=True, input=payload, stdout=subprocess.PIPE, timeout=60, check=True)
    return json.loads(run.stdout)


def prepare():
    # Stage only public compiler inputs and runners, never the repository or Cargo home.
    rust = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
    with tempfile.TemporaryDirectory() as context:
        stage = Path(context)
        for file in (HERE / "Dockerfile", HERE / "runner.cjs", ROOT / "tests/wasi.mjs",
                     Path(shutil.which("node"))):
            shutil.copyfile(file, stage / file.name)
        subprocess.run([
            "git", "archive", "-o", stage / "compiler.tar",
            "900e0cbce6f309ec62406faf692cfc38e03b9f2a", "src", "Cargo.toml", "Cargo.lock",
            "examples/hello.blasto", "benchmarks/open-model/contexts", "LICENSE",
            "THIRD_PARTY_NOTICES.txt",
        ], cwd=ROOT, check=True)
        subprocess.run(["cargo", "vendor", "--quiet", "--locked", "--offline", stage / "vendor"],
                       cwd=ROOT, stdout=subprocess.DEVNULL, check=True)
        shutil.copytree(Path(rust) / "lib/rustlib/wasm32-wasip1", stage / "wasm32-wasip1")
        subprocess.run([*DOCKER, "build", "--network=none", "-t", IMAGE, stage], check=True)
    hello = measure((ROOT / "examples/hello.blasto").read_text(), [[[], "Hello, Blasto!"]])
    for target in ("native", "wasi"):
        if hello[target]["runs"] != [{"status": 0, "stdout": "Hello, Blasto!\n"}]:
            raise RuntimeError(hello)
    print("Native and WASI smoke checks passed")


if __name__ == "__main__":
    prepare()
