#!/usr/bin/env bash
# Run from the repository after cargo build --release --locked has cached crates.
set -euo pipefail
dest=${1:?provide a path for the probe executable}
here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
git -C "$(git rev-parse --show-toplevel)" archive 900e0cbce6f309ec62406faf692cfc38e03b9f2a \
    Cargo.toml Cargo.lock src LICENSE THIRD_PARTY_NOTICES.txt examples/hello.blasto \
    benchmarks/open-model/contexts | tar -x -C "$scratch"
# Only the temporary entry point changes. The frontend stays byte-identical.
sed -i '1i#![allow(dead_code)]' "$scratch/src/main.rs"
sed -i 's/^fn main() -> ExitCode {/fn unused_cli() -> ExitCode {/' "$scratch/src/main.rs"
cat "$here/probe.rs" >> "$scratch/src/main.rs"
(cd "$scratch" && cargo build --locked --offline --quiet --target-dir target)
install -m 755 "$scratch/target/debug/blasto" "$dest"
