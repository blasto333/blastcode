"""Build the pinned compiler and score reviewed sources inside offline Docker."""

import argparse
import hashlib
import io
import json
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import uuid


SNAPSHOT = "900e0cbce6f309ec62406faf692cfc38e03b9f2a"
IMAGE = f"syntax-02-blasto:{SNAPSHOT[:7]}"
DOCKER = ["docker", "--host", "unix:///var/run/docker.sock"]
WASI_STD = "rust-std-1.88.0-wasm32-wasip1.tar.xz"
WASI_SHA = "d8b9068daa681ad309f628254d0019b13f51690769d7e26d22469d97bde74248"
DOCKERFILE = f"""\
FROM node:22-bookworm-slim@sha256:bb1bfa8eeb0ecbb463fc52f1b689d147b73f53cc57ab6cf0d22eb27504e27070 AS node
FROM rust:1.88.0-slim-bookworm@sha256:38bc5a86d998772d4aec2348656ed21438d20fcdce2795b56ca434cf21430d89 AS toolchain
COPY rust-std-wasi.tar.xz /usr/local/rustup/downloads/{WASI_SHA}
RUN --network=none rustup target add wasm32-wasip1
FROM toolchain AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock LICENSE THIRD_PARTY_NOTICES.txt ./
COPY src/ src/
COPY benchmarks/open-model/contexts/ benchmarks/open-model/contexts/
COPY examples/hello.blasto examples/
COPY vendor/ /vendor/
RUN --network=none cargo \\
    --config 'source.crates-io.replace-with="locked-vendor"' \\
    --config 'source.locked-vendor.directory="/vendor"' \\
    build --release --locked --offline
FROM toolchain
COPY --from=builder /build/target/release/blasto /usr/local/bin/blasto
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY tests/wasi.mjs /trusted/wasi.mjs
RUN mkdir /trusted/bin && printf '%s\\n' '#!/bin/sh' \\
    'exec /usr/local/bin/node --disable-wasm-trap-handler --max-old-space-size=96 "$@"' \\
    > /trusted/bin/node && chmod 755 /trusted/bin/node
ENV PATH="/trusted/bin:/usr/local/rustup/toolchains/1.88.0-x86_64-unknown-linux-gnu/bin:${{PATH}}"
LABEL org.opencontainers.image.revision="{SNAPSHOT}"
"""

# The same limits apply with Docker daemons that cannot delegate rootless cgroups.
# Set the address-space limit before Node starts, and avoid V8's large WASM guard regions.
START_WORKER = (
    'ulimit -v 2097152 && exec /usr/bin/timeout -k 2s 90s /usr/local/bin/node '
    '--disable-wasm-trap-handler --max-old-space-size=96 -e "$1"'
)
WORKER = r"""
const assert = require('node:assert/strict');
const { existsSync, readFileSync, writeFileSync } = require('node:fs');
const { networkInterfaces } = require('node:os');
const { spawnSync } = require('node:child_process');

// Refuse source before reading the request if the container lacks these controls.
assert.equal(process.getuid(), 65532);
assert.deepEqual(Object.keys(networkInterfaces()), ['lo']);
assert.ok(!existsSync('/workspace') && !existsSync('/var/run/docker.sock'));
const mounts = readFileSync('/proc/self/mountinfo', 'utf8').split('\n').map(line => line.split(' '));
const root = mounts.find(fields => fields[4] === '/');
const temp = mounts.find(fields => fields[4] === '/tmp');
assert.ok(root?.[5].split(',').includes('ro'));
assert.ok(temp?.includes('tmpfs') && /(?:^|,)size=131072k(?:,|$)/.test(temp.at(-1)));
const status = readFileSync('/proc/self/status', 'utf8');
assert.match(status, /^CapEff:\s+0+$/m);
assert.match(status, /^NoNewPrivs:\s+1$/m);
assert.match(status, /^Seccomp:\s+2$/m);
const limits = readFileSync('/proc/self/limits', 'utf8');
assert.match(limits, /^Max cpu time\s+20\s+20\s+seconds/m);
assert.match(limits, /^Max address space\s+2147483648\s+2147483648\s+bytes/m);
assert.match(limits, /^Max processes\s+128\s+128\s+processes/m);
assert.match(limits, /^Max file size\s+33554432\s+33554432\s+bytes/m);
assert.match(limits, /^Max open files\s+128\s+128\s+files/m);

function run(exe, args, timeout = 10000) {
    const result = spawnSync(exe, args, {
        cwd: '/tmp',
        env: { HOME: '/tmp', TMPDIR: '/tmp', PATH: process.env.PATH, RUSTUP_AUTO_INSTALL: '0' },
        input: '',
        encoding: 'utf8',
        timeout,
        killSignal: 'SIGKILL',
        maxBuffer: 64 * 1024,
    });
    return { status: result.status, stdout: result.stdout, stderr: result.stderr,
             signal: result.signal, error: result.error?.code ?? null };
}

const request = JSON.parse(readFileSync(0, 'utf8'));
const blasto = '/usr/local/bin/blasto';
if (request.versions) {
    console.log(JSON.stringify({
        blasto: run(blasto, ['--version']), rustc: run('rustc', ['--version']), node: process.version,
    }));
} else {
    const { source, cases } = request;
    const file = 'program.blasto';
    writeFileSync(file, source);
    const report = { check: run(blasto, ['check', file, '--json']), doc: null, native: null, wasi: null };
    if (report.check.status === 0) {
        report.doc = run(blasto, ['doc', file, '--json']);
        const nativeTest = run(blasto, ['test', file, '--release', '--json']);
        const noTests = nativeTest.status === 1 && nativeTest.stdout?.includes('"code":"no_tests"');
        const node = '/usr/local/bin/node';
        const targets = [
            ['native', 'program', [], './program', []],
            ['wasi', 'program.wasm', ['--target', 'wasm32-wasip1'], node,
                ['--disable-wasm-trap-handler', '--max-old-space-size=96', '--no-warnings',
                 '/trusted/wasi.mjs', 'program.wasm']],
        ];
        for (const [name, binary, flags, exe, args] of targets) {
            const build = run(blasto, ['build', file, '--release', '-o', binary, ...flags]);
            const tests = name === 'native' ? nativeTest :
                (noTests ? null : run(blasto, ['test', file, '--release', '--json', ...flags]));
            const runs = build.status === 0 ? cases.map(input => run(exe, [...args, ...input], 2000)) : [];
            report[name] = { build, tests, runs };
        }
    }
    console.log(JSON.stringify(report));
}
"""


def _digest(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def _download(url: str, destination: Path, checksum: str) -> None:
    subprocess.run(
        ["curl", "--fail", "--silent", "--show-error", "--location", "--proto", "=https",
         "--proto-redir", "=https", "--output", str(destination), url],
        check=True,
        timeout=90,
    )
    if _digest(destination) != checksum:
        raise RuntimeError(f"digest mismatch for {url}")


def _vendor(context: Path) -> None:
    packages = tomllib.loads((context / "Cargo.lock").read_text(encoding="utf8"))["package"]
    vendor = context / "vendor"
    vendor.mkdir()
    archive = context / "dependency.crate"
    for package in packages:
        source = package.get("source")
        if source is None:
            continue
        if source != "registry+https://github.com/rust-lang/crates.io-index":
            raise RuntimeError(f"unexpected Cargo source {source}")
        name = package["name"]
        version = f"{name}-{package['version']}"
        checksum = package["checksum"]
        _download(f"https://static.crates.io/crates/{name}/{version}.crate", archive, checksum)
        with tarfile.open(archive) as crate:
            crate.extractall(vendor, filter="data")
        directory = vendor / version
        files = {p.relative_to(directory).as_posix(): _digest(p)
                 for p in sorted(directory.rglob("*")) if p.is_file()}
        (directory / ".cargo-checksum.json").write_text(
            json.dumps({"files": files, "package": checksum}), encoding="utf8"
        )
    archive.unlink()


def prepare(repo: Path, scratch: Path) -> None:
    """Build a trusted local image with no working tree or runtime credentials."""
    entries = (
        "Cargo.toml", "Cargo.lock", "LICENSE", "THIRD_PARTY_NOTICES.txt", "src",
        "benchmarks/open-model/contexts", "examples/hello.blasto", "tests/wasi.mjs",
    )
    archive = subprocess.check_output(
        ["git", "archive", SNAPSHOT, *entries], cwd=repo, timeout=20
    )
    scratch.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="syntax-02-image-", dir=scratch) as directory:
        context = Path(directory)
        with tarfile.open(fileobj=io.BytesIO(archive)) as snapshot:
            snapshot.extractall(context, filter="data")
        _download(f"https://static.rust-lang.org/dist/2025-06-26/{WASI_STD}",
                  context / "rust-std-wasi.tar.xz", WASI_SHA)
        _vendor(context)
        (context / "Dockerfile").write_text(DOCKERFILE, encoding="utf8")
        subprocess.run(
            [*DOCKER, "build", "--platform", "linux/amd64", "--tag", IMAGE, str(context)],
            check=True,
            timeout=600,
        )


def _container(request: dict) -> dict:
    data = json.dumps(request, ensure_ascii=True)
    if len(data) > 128 * 1024:
        raise ValueError("verification request exceeds 128 KiB")
    name = f"syntax-02-{uuid.uuid4().hex}"
    command = [
        *DOCKER, "run", "--name", name, "--rm", "--init", "--interactive", "--pull=never",
        "--network=none", "--read-only", "--user=65532:65532", "--cap-drop=ALL",
        "--security-opt=no-new-privileges", "--cgroupns=private",
        "--ulimit=cpu=20:20", "--ulimit=fsize=33554432:33554432", "--ulimit=nproc=128:128",
        "--ulimit=nofile=128:128", "--ulimit=core=0:0",
        "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=128m,mode=1777", "--workdir=/tmp",
        "--env=HOME=/tmp", "--entrypoint=/bin/sh", IMAGE, "-c", START_WORKER, "sandbox", WORKER,
    ]
    try:
        result = subprocess.run(command, input=data, capture_output=True, text=True, timeout=100)
    except (KeyboardInterrupt, subprocess.TimeoutExpired):
        subprocess.run(
            [*DOCKER, "rm", "--force", name], capture_output=True, timeout=5, check=False
        )
        raise
    if result.returncode:
        raise RuntimeError(f"isolated verifier failed ({result.returncode}): {result.stderr.strip()}")
    return json.loads(result.stdout)


def verify(source: str, cases: list[list[str]]) -> dict:
    """Compile an inspected Blasto source and run argument lists on both targets."""
    if len(cases) > 32:
        raise ValueError("at most 32 argument lists per source")
    return _container({"source": source, "cases": cases})


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    build = commands.add_parser("prepare", help="build the trusted verification image")
    build.add_argument("--repo", type=Path, default=Path.cwd())
    build.add_argument("--scratch", type=Path, required=True)
    commands.add_parser("versions", help="report tool versions after verifying isolation")
    check = commands.add_parser("verify", help="verify a reviewed source on both targets")
    check.add_argument("request", type=Path, help='JSON object with "source" and "cases" fields')
    args = parser.parse_args()
    if args.command == "prepare":
        prepare(args.repo, args.scratch)
        return
    if args.command == "versions":
        result = _container({"versions": True})
    else:
        request = json.loads(args.request.read_text(encoding="utf8"))
        result = verify(request["source"], request["cases"])
    json.dump(result, sys.stdout, ensure_ascii=False, indent=2)
    print()


if __name__ == "__main__":
    main()
