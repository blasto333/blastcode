# Blastcode for npm

The proposed package `@blasto333/blastcode` exposes **blastc**. Scope ownership is unverified. No registry publication is part of this build. The unrelated unscoped `blast` and `blastcode` packages do not install this compiler.

Use Node.js 22 or newer with npm optional dependencies enabled. The launcher invokes the exact matching native compiler for Linux x64 (glibc), macOS ARM64 or Windows x64. No install scripts or runtime downloads are required. Building Blastcode programs still requires a working Rust toolchain and system linker.

## Offline development

From the repository root, build the compiler with `cargo build --release --locked`. Then run the smoke test with that executable. Use `blastc.exe` on Windows.

```sh
node packaging/npm/smoke.mjs target/release/blastc
node packaging/npm/pack.mjs --host target/release/blastc dist/npm
```

For a release, stage all three binaries in `dist/{linux-x64,darwin-arm64,win32-x64}/` as `blastc` or `blastc.exe`. Generate the four tarballs with `node packaging/npm/pack.mjs dist dist/npm`. Version numbers come from Cargo.toml.

The `--host` build writes two archives to `dist/npm`. Copy both to a separate npm project and install them together. These filenames assume Linux x64 and version 0.1.0. Substitute the names printed by the build on other hosts.

```sh
npm install --offline --ignore-scripts --save-dev ./blasto333-blastcode-linux-x64-0.1.0.tgz ./blasto333-blastcode-0.1.0.tgz
./node_modules/.bin/blastc --version
./node_modules/.bin/blastc new hello
./node_modules/.bin/blastc run hello/src/main.blast
```

For a future registry release, verify scope ownership, test every target, and publish all platform packages before the launcher.
