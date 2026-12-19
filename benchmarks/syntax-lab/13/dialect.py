"""Export a private compiler tree for the result-colon experiment."""

import argparse
import hashlib
import io
from pathlib import Path
import subprocess
import tarfile


ROOT = Path(__file__).resolve().parents[3]
SNAPSHOT = "900e0cbce6f309ec62406faf692cfc38e03b9f2a"
FRONTEND = "90cebe6ed294613e53047ee0d0999490b3cb46b86c19a7730d6b3adabec1f469"


def patch(source):
    if hashlib.sha256(source).hexdigest() != FRONTEND:
        raise ValueError("Unexpected src/frontend.rs")
    # Keep @GET field arrows, Rust output and the edit recovery rules intact.
    for old, new in (
        (b'self.expect("->")?;', b'self.expect(":")?;'),
        (b'signature.push_str(" -> ");', b'signature.push_str(": ");'),
    ):
        if source.count(old) != 1:
            raise ValueError(f"Expected a unique patch site for {old!r}")
        source = source.replace(old, new)
    return source


def export(destination):
    destination = destination.resolve()
    if destination.is_relative_to(ROOT):
        raise ValueError("Choose a fresh directory outside the checkout")
    archive = subprocess.check_output(
        ["git", "archive", "--format=tar", SNAPSHOT, "Cargo.toml", "Cargo.lock",
         "LICENSE", "THIRD_PARTY_NOTICES.txt", "src", "examples/hello.blasto",
         "benchmarks/open-model/contexts"],
        cwd=ROOT,
    )
    destination.mkdir(mode=0o700)
    with tarfile.open(fileobj=io.BytesIO(archive)) as files:
        files.extractall(destination, filter="data")
    frontend = destination / "src/frontend.rs"
    frontend.write_bytes(patch(frontend.read_bytes()))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    export(parser.parse_args().destination)
