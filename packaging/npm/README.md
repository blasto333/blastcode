# Blasto for npm

The [public blasto package](https://www.npmjs.com/package/blasto) exposes the **blasto** command. Install it with `npm install --global blasto`. The 0.2.0 source preview accepts only `.blasto` files. The original 0.1.0 release uses the old extension. These scripts build local archives and never publish them.

Use Node.js 22 or newer. Supported hosts are Linux x64 (glibc), macOS ARM64 and Windows x64. The launcher needs no install scripts or runtime downloads. Building Blasto programs still requires a working Rust toolchain and system linker.

## Local development

From the repository root, build with `cargo build --release --locked`. Use `blasto.exe` on Windows.

```sh
node packaging/npm/smoke.mjs target/release/blasto
node packaging/npm/pack.mjs --host target/release/blasto dist/npm
```

Copy both archives from `dist/npm` to a separate npm project and install them together. These filenames assume Linux x64 and version 0.2.0. Use the names printed by the build for your host.

```sh
npm install --offline --ignore-scripts --save-dev ./blasto333-blasto-linux-x64-0.2.0.tgz ./blasto-0.2.0.tgz
./node_modules/.bin/blasto --version
./node_modules/.bin/blasto new hello
./node_modules/.bin/blasto run hello/src/main.blasto
```

## Release packaging

Stage the three tested native binaries as `dist/linux-x64/blasto`, `dist/darwin-arm64/blasto` and `dist/win32-x64/blasto.exe`. Versions come from Cargo.toml. Choose **one** release format per version. Both formats produce a launcher with the same npm name and filename, so keep their outputs separate.

**Standalone preview** bundles all three compilers in a single unscoped package with no npm dependencies. The packer checks binary formats and architectures. Run the offline smoke test on each supported host before release.

```sh
node packaging/npm/pack.mjs --standalone dist dist/standalone
node packaging/npm/smoke.mjs --standalone dist/standalone/blasto-0.2.0.tgz
```

Install the standalone archive directly in a separate npm project with `npm install --offline --ignore-scripts --save-dev ./blasto-0.2.0.tgz`.

**Split release** keeps downloads smaller by using exact optional dependencies on `@blasto333/blasto-<platform>`. Generate all four tarballs with `node packaging/npm/pack.mjs dist dist/npm`. This format requires npm optional dependencies enabled. Verify scope ownership and publish the three platform packages before the unscoped launcher.
