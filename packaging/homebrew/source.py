"""Prepare the source tap formula for an exact GitHub release commit."""

import argparse
import hashlib
import io
import re
import subprocess
import tarfile
import tomllib
from pathlib import Path
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/blastoinc/blasto/archive/"
VERSION = r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}"


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def candidate(version, commit):
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text())
    package = manifest["package"]
    if not re.fullmatch(VERSION, version) or version != package["version"]:
        raise SystemExit("Expected the numeric release version from Cargo.toml.")
    if commit != git("rev-parse", "HEAD"):
        raise SystemExit("Checkout differs from the requested release commit.")

    formula = (ROOT / "Formula/blasto.rb").read_text()

    def field(name, pattern):
        values = re.findall(rf'^  {name} "({pattern})"$', formula, re.MULTILINE)
        if len(values) != 1:
            raise SystemExit(f"Expected one valid {name} in the source formula.")
        return values[0]

    previous = field("version", VERSION)
    url = field("url", re.escape(BASE) + r"[0-9a-f]{40}\.tar\.gz")
    old_digest = field("sha256", r"[0-9a-f]{64}")
    pinned = url.removeprefix(BASE).removesuffix(".tar.gz")
    if tuple(map(int, previous.split("."))) > tuple(map(int, version.split("."))):
        raise SystemExit("Refusing to downgrade the Homebrew formula.")
    if version == previous:
        # A docs-only change or the formula commit itself must not republish a version.
        if git("diff", "--name-only", pinned, commit, "--", "Cargo.toml", "Cargo.lock",
               "src", ":(glob)examples/*.blasto", "build.rs", ".cargo", "LICENSE", "THIRD_PARTY_NOTICES.txt"):
            raise SystemExit("The pinned compiler differs. Bump the release version first.")
        commit = pinned

    target = f"{BASE}{commit}.tar.gz"
    with urlopen(target, timeout=60) as response:
        archive = response.read()
    with tarfile.open(fileobj=io.BytesIO(archive), mode="r:gz") as source:
        if source.pax_headers.get("comment") != commit:
            raise SystemExit("GitHub archive commit mismatch.")
    digest = hashlib.sha256(archive).hexdigest()
    if version == previous:
        if digest != old_digest:
            raise SystemExit("Existing Homebrew archive SHA-256 mismatch.")
        return formula
    # Keep existing pins immutable. New releases can build from an empty Cargo cache.
    fetch = '    system "cargo", "fetch", "--locked"'
    install = '    system "cargo", "install", *std_cargo_args, "--offline"'
    if manifest.get("dependencies") and fetch not in formula:
        if formula.count(install) != 1:
            raise SystemExit("Expected one offline Cargo install in the source formula.")
        formula = formula.replace(install, f"{fetch}\n{install}")
    # A formula revision only applies to the previous upstream version.
    formula = re.sub(r"^  revision [0-9]+\n", "", formula, flags=re.MULTILINE)
    return (formula.replace(f'  version "{previous}"', f'  version "{version}"')
            .replace(url, target).replace(old_digest, digest))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version")
    parser.add_argument("commit")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.write_text(candidate(args.version, args.commit))
