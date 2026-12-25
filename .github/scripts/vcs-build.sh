#!/usr/bin/env bash
# Shared by the Rust containers on Bitbucket and Origin.
set -euo pipefail

apt-get update
apt-get install -y --no-install-recommends python3
rustup component add rustfmt clippy
python3 -B .github/scripts/test-vcs-provider.py
python3 -B .github/test-blasto-setup.py
cargo fmt --all -- --check
rustfmt --edition 2021 --check src/lists.rs.template src/ranges.rs.template src/builtins.rs.template src/conversions.rs.template
cargo fetch --locked
python3 -B packaging/notices.py
python3 -B packaging/homebrew/test-source.py
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --locked --offline
cargo package --locked --offline
cargo build --release --locked --offline
target/release/blasto run examples/hello.blasto | grep -Fx 'Hello, Blasto!'

# BlastoSpec coverage. A required check stops the build; see docs/blastospec-enforcement.md.
python3 -B scripts/blastospec_coverage.py
