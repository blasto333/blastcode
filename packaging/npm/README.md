# Blasto for npm

The [public blasto package](https://www.npmjs.com/package/blasto) exposes the **blasto** command. Install it with `npm install --global blasto`. The 0.2.0 source preview accepts only `.blasto` files. Check the version on npm before installing.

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


## Configure trusted publishing

In the [npm package settings](https://www.npmjs.com/package/blasto/access), add **GitHub Actions** as a [trusted publisher](https://docs.npmjs.com/trusted-publishers/). Use owner `blasto333`, repository `blasto`, and workflow filename **`release.yml`**. Leave the environment blank and allow **npm publish**. npm checks the calling workflow's filename for reusable workflows. No npm token is needed.

Run the [release workflow](../../.github/workflows/release.yml) on `main` with npm selected. Rehearse first with publication disabled. The [npm workflow](../../.github/workflows/npm.yml) checks the version against Cargo and npm, inspects the standalone archive built in the same run and tests an offline installation. An existing version skips publication. A dry run cannot confirm npm authorization.

When publication is enabled, a separate job uses GitHub OIDC to publish the exact tested tarball with provenance and verifies its SHA-512 integrity on npm. Both the calling job and the publishing job need `id-token: write`. Only the standalone package is published.
