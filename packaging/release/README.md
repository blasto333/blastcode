# Native packages

Run these commands from the repository root with Python 3.11+ and a Rust 1.88 toolchain. This example builds for an x64 Linux host with glibc. Use a fresh output directory.

```sh
cargo build --release --locked
python3 packaging/release/package.py stage linux-x64 target/release/blastc dist
python3 packaging/release/package.py bundle dist
(cd dist/downloads && sha256sum -c SHA256SUMS)
tar xzf dist/downloads/*-linux-x64.tar.gz -C dist
dist/blastc doctor
dist/blastc run examples/hello.blast
```

The host label identifies the machine **running the compiler**. Use the matching native build for each host. Existing archives in the output directory block a new bundle. The archive includes the compiler CLI. To compile applications, users also need a compatible Rust toolchain and linker.

| CI runner | Staging path | Archive |
| --- | --- | --- |
| Ubuntu 22.04 x64 | `dist/linux-x64/blastc` | `blastcode-<version>-linux-x64.tar.gz` |
| macOS 15 Apple Silicon | `dist/darwin-arm64/blastc` | `blastcode-<version>-darwin-arm64.tar.gz` |
| Windows Server 2022 x64 | `dist/win32-x64/blastc.exe` | `blastcode-<version>-win32-x64.zip` |

## Release review

The [build workflow](../../.github/workflows/build.yml) checks the CLI and a local npm installation on each host. It merges the three staging directories and runs `bundle --complete`. The `downloads` artifact holds native archives and SHA-256 checksums. The `package-candidates` artifact holds the [Homebrew formula](../homebrew/) and [npm tarballs](../npm/). The unsigned [Windows installer](../windows/) is a separate test artifact.

Only a push of a tag matching `v<version>` from Cargo.toml can create a draft GitHub Release. Manual runs, branches and pull requests only produce CI artifacts. No workflow publishes to registries, submits WinGet manifests or makes a release public.

Review platform test results and provenance before publishing. The initial workflow does not sign or notarize binaries. If adding signatures or otherwise changing files, stage the final files again and regenerate every archive, checksum, package and formula before release. Verify installers and the final asset URLs before distributing the package-manager metadata.
