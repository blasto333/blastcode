"""Assemble the optional Linux x64 offline SDK. Requires Python 3.11+."""

import hashlib
import json
import os
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
NAME = f"blasto-sdk-{VERSION}-linux-x64"
HOST = "x86_64-unknown-linux-gnu"
TARGET = "x86_64-unknown-linux-musl"
OUT = ROOT / "dist/sdk"
EXAMPLES = (
    "hello.blasto", "tickets.blasto", "web.blasto", "gate.blasto",
    "eligibility.blasto", "discount.blasto", "cart.blasto",
    "remove-item.blasto", "pantry.blasto", "empty-cart.blasto",
    "repair/cart-reply.json", "repair/cart.tests", "repair/price.blasto", "repair/reply.json",
    "generation/quote.blasto", "generation/quote.tests", "generation/reply.json",
    "migration/add.php", "migration/typed.php", "migration/cart.php", "migration/cart.blasto",
)


def toolchain():
    version = subprocess.check_output(["rustc", "-vV"], text=True).splitlines()
    if f"host: {HOST}" not in version or "release: 1.88.0" not in version:
        raise SystemExit(f"Use Rust 1.88.0 for {HOST}")
    root = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    paths = [
        root / "bin/rustc",
        root / f"lib/rustlib/{HOST}/bin/rust-lld",
        root / "share/doc/rust",
        *sorted(set(root.glob("lib/*.so*")) | set(root.glob("lib/libLLVM*"))),
    ]
    for target in (TARGET, "wasm32-wasip1"):
        lib = root / f"lib/rustlib/{target}/lib"
        if not lib.is_dir():
            raise SystemExit(f"Missing target. Run rustup target add {target}")
        paths.append(lib)
    return {f"toolchain/{p.relative_to(root)}": p for p in paths}


def build(work):
    env = dict(
        os.environ,
        CARGO_TARGET_DIR=str(work / "target"),
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER="rust-lld",
    )
    env.setdefault("CC_x86_64_unknown_linux_musl", "musl-gcc")

    # Build the same dependency graph used by the ordinary server backend.
    (work / "src").mkdir()
    (work / "src/main.rs").write_text("fn main() {}\n")
    for ext in ("toml", "lock"):
        shutil.copyfile(ROOT / f"src/http.{ext}.template", work / f"Cargo.{ext}")
    for directory in (ROOT, work):
        subprocess.run(["cargo", "fetch", "--locked"], cwd=directory, env=env, check=True)
    cargo = ["cargo", "build", "--locked", "--offline", "--release", "--target", TARGET]
    subprocess.run([*cargo, "--features", "bundled-sdk"], cwd=ROOT, env=env, check=True)
    files = {"bin/blasto": work / f"target/{TARGET}/release/blasto"}
    files["lib/http/Cargo.lock"] = work / "Cargo.lock"
    messages = subprocess.check_output(
        [*cargo, "--message-format=json-render-diagnostics"], cwd=work, env=env, text=True
    )
    crates = set()
    for record in map(json.loads, messages.splitlines()):
        if record["reason"] != "compiler-artifact":
            continue
        for path in map(Path, record["filenames"]):
            if path.suffix != ".rlib":
                continue
            name = record["target"]["name"]
            if name in crates:
                raise ValueError(f"Ambiguous HTTP dependency: {name}")
            crates.add(name)
            files[f"lib/http/{path.name}"] = path
            manifest = Path(record["manifest_path"])
            package = tomllib.loads(manifest.read_text())["package"]
            label = f"{package['name']}-{package['version']}"
            prefixes = ("LICENSE", "LICENCE", "NOTICE", "COPYING", "COPYRIGHT")
            notices = [
                p for p in manifest.parent.iterdir()
                if p.is_file() and p.name.upper().startswith(prefixes)
            ]
            if not notices:
                raise ValueError(f"No license found for {label}")
            for notice in notices:
                files[f"licenses/http/{label}/{notice.name}"] = notice
    direct = tomllib.loads((work / "Cargo.toml").read_text())["dependencies"]
    missing = {name.replace("-", "_") for name in direct} - crates
    if missing:
        raise ValueError(f"Missing HTTP dependencies: {missing}")
    return files


def normalize(info):
    info.uid = info.gid = info.mtime = 0
    info.uname = info.gname = ""
    info.mode = 0o755 if info.isdir() or info.mode & 0o111 else 0o644
    return info


def main():
    files = toolchain()
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        work = Path(tmp)
        files.update(build(work))
        files["LICENSE"] = ROOT / "LICENSE"
        files["isolate-image.txt"] = ROOT / "src/isolate-image.txt"
        files["AGENTS.md"] = ROOT / "packaging/sdk/agent-guide.md"
        files["README.md"] = ROOT / "packaging/sdk/README.md"
        for name in EXAMPLES:
            files[f"examples/{name}"] = ROOT / "examples" / name
        for doc in (ROOT / "docs/language").glob("*.md"):
            files[f"docs/language/{doc.name}"] = doc

        # Stream the compiler and target libraries directly from the sysroot.
        archive = work / f"{NAME}.tar.xz"
        print(f"Compressing {archive.name}", flush=True)
        with tarfile.open(archive, "w:xz", preset=2, dereference=True) as tar:
            for name, path in sorted(files.items()):
                tar.add(path, arcname=f"{NAME}/{name}", filter=normalize)
        with archive.open("rb") as data:
            digest = hashlib.file_digest(data, "sha256").hexdigest()
        archive.replace(OUT / archive.name)
        (OUT / "SHA256SUMS").write_text(f"{digest}  {archive.name}\n")
        print(f"{digest}  {archive.name}")


if __name__ == "__main__":
    main()
