"""Build the command for one reviewed answer on Ubuntu 24.04 or Debian 13 x64."""
import io
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
USR = Path("/usr")


def empty_image(client):
    # Import once per command, with no build context, base image, or host files.
    archive = io.BytesIO()
    with tarfile.open(fileobj=archive, mode="w", format=tarfile.USTAR_FORMAT) as tar:
        for name in ("dev", "etc", "proc", "sys", "tmp", "root", "tool", "tools",
                     "usr", "usr/bin", "usr/lib", "usr/lib64", "usr/libexec"):
            entry = tarfile.TarInfo(name)
            entry.type, entry.mode = tarfile.DIRTYPE, 0o755
            tar.addfile(entry)
        for name, target in (("bin", "usr/bin"), ("lib", "usr/lib"), ("lib64", "usr/lib64"),
                             ("usr/lib64/ld-linux-x86-64.so.2", "../lib/x86_64-linux-gnu/ld-linux-x86-64.so.2")):
            entry = tarfile.TarInfo(name)
            entry.type, entry.linkname = tarfile.SYMTYPE, target
            tar.addfile(entry)
    image = subprocess.check_output([*client, "import", "-"], input=archive.getvalue(),
                                    env={"PATH": "/usr/bin:/bin"}, timeout=30).decode("ascii").strip()
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", image):
        raise ValueError("expected a local Docker image ID")
    return image


def mount(source, target, directory=False):
    path = source.resolve(strict=True)
    if any(c in str(path) for c in ',"\r\n') or not (path.is_dir() if directory else path.is_file()):
        raise ValueError(f"invalid tool mount for {target}")
    # Exclude nested mounts, including any that might be writable.
    options = ",bind-recursive=disabled" if directory else ""
    return ["--mount", f"type=bind,source={path},target={target},readonly{options}"]


def sandbox(blasto):
    uid, gid = os.getuid(), os.getgid()
    if not uid or not gid:
        raise ValueError("use a non-root runner account")
    rust = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    if (not rust.is_absolute() or rust.name != "1.88.0-x86_64-unknown-linux-gnu"
            or not (rust / "bin/rustc").is_file()
            or not (rust / "lib/rustlib/wasm32-wasip1/lib").is_dir()):
        raise ValueError("expected Rust 1.88.0 with wasm32-wasip1")
    node, docker = shutil.which("node"), shutil.which("docker")
    if not node or not docker:
        raise ValueError("install Node.js 22 or newer and Docker")
    # Use the system interpreter's own libraries even when setup-python is on PATH.
    python = (USR / "bin/python3").resolve(strict=True).name
    if not re.fullmatch(r"python3\.\d+", python):
        raise ValueError("expected a versioned system Python 3 interpreter")

    # As in src/isolate.rs, avoid the user's Docker credentials, proxy config and
    # remote contexts. replay.run also clears the client environment except PATH.
    client = [str(Path(docker).resolve(strict=True)), "--config=/var/empty",
              "--host=unix:///var/run/docker.sock"]
    command = [
        *client,
        "run", "--rm", "-i", "--init", "--pull=never", "--network=none", "--read-only",
        f"--user={uid}:{gid}", "--cap-drop=ALL", "--security-opt=no-new-privileges",
        "--cgroupns=private", "--cpus=1", "--memory=768m", "--memory-swap=768m",
        "--pids-limit=128", "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=128m,mode=1777",
        "--workdir=/tmp", "--env=HOME=/tmp", "--env=PATH=/tool/bin:/tools:/usr/bin:/bin",
        *mount(rust, "/tool", directory=True),
        *mount(blasto, "/tools/blasto"),
        *mount(Path(node), "/tools/node"),
        *mount(HERE / "worker.py", "/worker.py"),
        *mount(ROOT / "tests/wasi.mjs", "/wasi.mjs"),
        *mount(USR / "bin/dash", "/usr/bin/sh"),
    ]
    # Keep the runner's dynamic loader, libraries and compiler together.
    for tool in ("python3", "prlimit", "timeout", "cc", "as", "ld"):
        command += mount(USR / "bin" / tool, "/usr/bin/" + tool)
    libraries = ["lib/" + python, "lib/x86_64-linux-gnu", "lib/gcc"]
    if (USR / "libexec/gcc").is_dir():
        libraries.append("libexec/gcc")
    for library in libraries:
        command += mount(USR / library, "/usr/" + library, directory=True)
    # End the container before replay.run's separate 120-second client timeout.
    return command + [
        "--entrypoint=/usr/bin/timeout", empty_image(client), "-k", "2s", "105s",
        "/usr/bin/prlimit", "--cpu=30", "--fsize=33554432", "--nofile=256",
        "--core=0", "--", "/usr/bin/python3", "-IBS", "/worker.py",
    ]
