# Native packages

Run these commands from the repository root with Python 3.11+ and a Rust 1.88 toolchain. This example builds for an x64 Linux host with glibc. Use a fresh output directory.

```sh
cargo build --release --locked
python3 packaging/release/package.py stage linux-x64 target/release/blasto dist
python3 packaging/release/package.py bundle dist
(cd dist/downloads && sha256sum -c SHA256SUMS)
tar xzf dist/downloads/*-linux-x64.tar.gz -C dist
dist/blasto doctor
dist/blasto run examples/hello.blasto
```

The host label identifies the machine **running the compiler**. Use the matching native build for each host. Existing archives in the output directory block a new bundle. The archive includes the compiler CLI. To compile applications, users also need a compatible Rust toolchain and linker.

| CI runner | Staging path | Archive |
| --- | --- | --- |
| Ubuntu 22.04 x64 | `dist/linux-x64/blasto` | `blasto-<version>-linux-x64.tar.gz` |
| macOS 15 Apple Silicon | `dist/darwin-arm64/blasto` | `blasto-<version>-darwin-arm64.tar.gz` |
| Windows Server 2022 x64 | `dist/win32-x64/blasto.exe` | `blasto-<version>-win32-x64.zip` |

## Release review

The [build workflow](../../.github/workflows/build.yml) checks the CLI and a local npm installation on each host. It merges the three staging directories and runs `bundle --complete`. The `downloads` artifact holds native archives and SHA-256 checksums. The `package-candidates` artifact holds the [Homebrew formula](../homebrew/) and [npm tarballs](../npm/). The unscoped standalone npm preview under `standalone/` bundles all three compilers. The alternative split packages are in `npm/`. Choose one format for a release. The unsigned [Windows installer](../windows/) is a separate test artifact.

Only a push of a tag matching `v<version>` from Cargo.toml can create a draft GitHub Release. Manual runs, branches and pull requests only produce CI artifacts. Publishing to crates.io or Docker Hub requires a separate manual workflow. The build workflow never submits WinGet manifests or makes a release public.

Review platform test results and provenance before publishing. The initial workflow does not sign or notarize binaries. If adding signatures or otherwise changing files, stage the final files again and regenerate every archive, checksum, package and formula before release. Verify installers and the final asset URLs before distributing the package-manager metadata.

## Publish to crates.io

The crate includes the compiler, CLI tests, two examples, lockfile, README and MIT license. Confirm the Cargo version is unused on crates.io. Run these checks from a clean release checkout.

```sh
cargo test --locked
cargo package --locked --list
cargo publish --locked --dry-run
```

For the first release, sign in to crates.io and verify an email address. Use a short-lived token with permission to publish new crates. Store it as the GitHub Actions repository secret `CARGO_REGISTRY_TOKEN`. Run [Publish Blasto to crates.io](../../.github/workflows/crates.yml) manually from main with the exact version. The publish step receives the credential only after verification. Remove the temporary secret and revoke the token after the release.

Alternatively, use `cargo login` on your own machine and run `cargo publish --locked` from the tested source checkout. Choose one route per release. Verify the published crate in a clean directory using `cargo install --locked blasto --version 0.2.0`, then run `blasto doctor`. Prefer crates.io trusted publishing for later releases.
