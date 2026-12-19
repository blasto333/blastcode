"""Prepare native Blasto archives without uploading anything. Python 3.11+."""

import argparse
import gzip
import hashlib
import io
import shutil
import tarfile
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
HOSTS = {"linux-x64": "blasto", "darwin-arm64": "blasto", "win32-x64": "blasto.exe"}


def stage(host, binary, dist):
    """Use npm host names in the shared staging tree, independent of archive format."""
    dest = dist / host / HOSTS[host]
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(binary, dest)
    dest.chmod(0o755)


def archive(host, binary, output):
    # Normalize permissions and timestamps, including after CI artifact download.
    name = f"blasto-{VERSION}-{host}"
    data = binary.read_bytes()
    if not data:
        raise ValueError(f"Empty executable: {binary}")
    files = [(binary.name, data, 0o755), ("LICENSE", (ROOT / "LICENSE").read_bytes(), 0o644)]
    if host == "win32-x64":
        path = output / (name + ".zip")
        with zipfile.ZipFile(path, "w") as zf:
            for filename, contents, mode in files:
                info = zipfile.ZipInfo(filename)
                info.create_system = 3
                info.external_attr = (0o100000 | mode) << 16
                zf.writestr(info, contents, compress_type=zipfile.ZIP_DEFLATED)
    else:
        path = output / (name + ".tar.gz")
        with path.open("wb") as raw, gzip.GzipFile(filename="", fileobj=raw, mode="wb", mtime=0) as gz:
            with tarfile.open(mode="w", fileobj=gz) as tar:
                for filename, contents, mode in files:
                    info = tarfile.TarInfo(filename)
                    info.size = len(contents)
                    info.mode = mode
                    tar.addfile(info, io.BytesIO(contents))
    return path


def bundle(dist, complete):
    files = {host: dist / host / exe for host, exe in HOSTS.items()}
    for host, binary in files.items():
        if (complete or binary.parent.exists()) and not binary.is_file():
            raise SystemExit(f"Missing {binary}")
    if not any(binary.is_file() for binary in files.values()):
        raise SystemExit("Stage at least one platform before bundling")
    output = dist / "downloads"
    # Require a fresh directory so no stale release can slip into the upload.
    output.mkdir()
    with (output / "SHA256SUMS").open("w", encoding="utf-8", newline="\n") as sums:
        for host, binary in sorted(files.items()):
            if binary.is_file():
                path = archive(host, binary, output)
                sums.write(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", action="version", version=VERSION)
    commands = parser.add_subparsers(dest="command", required=True)
    copy = commands.add_parser("stage")
    copy.add_argument("host", choices=HOSTS)
    copy.add_argument("binary", type=Path)
    copy.add_argument("dist", type=Path)
    pack = commands.add_parser("bundle")
    pack.add_argument("dist", type=Path)
    pack.add_argument("--complete", action="store_true", help="Require all three hosts")
    args = parser.parse_args()
    if args.command == "stage":
        stage(args.host, args.binary, args.dist)
    else:
        bundle(args.dist, args.complete)


if __name__ == "__main__":
    main()
