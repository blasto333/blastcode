# Blasto for npm

Three $5 items should cost $15. A cart that adds 5 and 3 charges only $8. Save the correct total in a test so you can catch that mistake before checkout. [Try it in your browser](https://blasto.dev/#examples) or install Blasto to run a `.blasto` file on your computer.

**Blasto 0.5.0** uses TypeScript-style syntax in `.blasto` files and compiles through safe Rust. The 0.4.0 compiler cannot run these examples. If you use 0.4.0, see the [matching examples](https://github.com/blastoinc/blasto/tree/v0.4.0/examples).

Use Node.js 22 or newer on Linux x64 (glibc), Apple Silicon Macs or Windows x64. The package includes the Blasto compiler. To compile programs, install [Rust](https://rustup.rs/) 1.88 or newer and a [system linker](https://github.com/blastoinc/blasto#install-from-source).

**Source preview after 0.5.0.** [Blasto Spec](https://github.com/blastoinc/blasto/tree/main/spec) checks rules and saved results offline. Check for `blasto spec --help` in a newer build. The npm launcher uses Node.js. The checker runs inside the bundled Blasto executable and needs no Rust installation.

## Run your first program

Check the available versions on [npm](https://www.npmjs.com/package/blasto?activeTab=versions). If you need a local build, see the [source instructions](https://github.com/blastoinc/blasto#install-from-source).

```sh
npm install --global blasto@0.5.0
blasto --version
blasto doctor
blasto new hello
blasto hello/src/main.blasto
```

You should see `Hello, Blasto!`. To try the cart, save this as `cart.blasto`.

```blasto
function main(): void {
    const price = 5;
    const quantity = 3;
    console.log(price * quantity);
}
```

```output
15
```

Run `blasto cart.blasto`. Change the quantity to `4` and run it again. The total changes from `15` to `20`. Add `--release` for an optimized build.

[Watch the Blasto vision in 32 seconds](https://blasto.dev/#film) · [Language goals](https://github.com/blastoinc/blasto/blob/main/GOALS.md) · [Compiler guide](https://github.com/blastoinc/blasto#build-and-inspect) · [Report an issue](https://github.com/blastoinc/blasto/issues)

## Windows x64 without npm

Check [GitHub Releases](https://github.com/blastoinc/blasto/releases) for the signed 0.5.0 MSI. If you prefer WinGet, check `winget show --id Blasto333.Blasto --exact --source winget` first. Once the catalog lists 0.5.0, run this command in PowerShell.

```powershell
winget install --id Blasto333.Blasto --exact --source winget --version 0.5.0
```

Open a new terminal and run `blasto doctor`. Building programs requires Rust, the MSVC C++ build tools and the Windows SDK.

## Local development

Build the CLI from the repository root with Rust and a C11 compiler. Use `blasto.exe` on Windows.

```sh
cargo fetch --locked
cargo build --release --locked --offline
node packaging/npm/smoke.mjs target/release/blasto
node packaging/npm/pack.mjs --host target/release/blasto dist/npm
```

Copy both archives from `dist/npm` to a separate npm project and install them together. The following examples use a local Linux x64 build of 0.5.0. Replace the filenames with the ones printed by your build.

```sh
npm install --offline --ignore-scripts --save-dev ./blastoinc-blasto-linux-x64-0.5.0.tgz ./blasto-0.5.0.tgz
./node_modules/.bin/blasto --version
./node_modules/.bin/blasto new hello
./node_modules/.bin/blasto hello/src/main.blasto
```

## Release packaging

Stage the three tested native binaries as `dist/linux-x64/blasto`, `dist/darwin-arm64/blasto` and `dist/win32-x64/blasto.exe`. Versions come from Cargo.toml. Choose **one** release format per version. Both formats produce a launcher with the same npm name and filename, so keep their outputs separate.

**Standalone release** bundles all three compilers in a single unscoped package with no npm dependencies. The packer checks binary formats and architectures. Run the offline smoke test on each supported host before release.

```sh
node packaging/npm/pack.mjs --standalone dist dist/standalone
node packaging/npm/smoke.mjs --standalone dist/standalone/blasto-0.5.0.tgz
```

Install the standalone archive directly in a separate npm project with `npm install --offline --ignore-scripts --save-dev ./blasto-0.5.0.tgz`.

**Split release** keeps downloads smaller by using exact optional dependencies on `@blastoinc/blasto-<platform>`. Generate all four tarballs with `node packaging/npm/pack.mjs dist dist/npm`. This format requires npm optional dependencies enabled. Verify scope ownership and publish the three platform packages before the unscoped launcher.


## Configure trusted publishing

In the [npm package settings](https://www.npmjs.com/package/blasto/access), add **GitHub Actions** as a [trusted publisher](https://docs.npmjs.com/trusted-publishers/). Use owner `blastoinc`, repository `blasto`, and workflow filename **`release.yml`**. Leave the environment blank and allow **npm publish**. npm checks the calling workflow's filename for reusable workflows. No npm token is needed.

Run the [release workflow](https://github.com/blastoinc/blasto/actions/workflows/release.yml) on `main` with npm selected. Rehearse first with publication disabled. The [npm workflow](https://github.com/blastoinc/blasto/blob/main/.github/workflows/npm.yml) checks the version against Cargo and npm, inspects the standalone archive built in the same run and tests an offline installation. An existing version skips publication. A dry run cannot confirm npm authorization.

When publication is enabled, a separate job uses GitHub OIDC to publish the exact tested tarball with provenance and verifies its SHA-512 integrity on npm. Both the calling job and the publishing job need `id-token: write`. Only the standalone package is published.

npm can take several minutes to make an accepted version visible. The workflow retries only the registry lookup for up to eight minutes. A missing or mismatched integrity value on a successful response fails immediately. If verification times out, **do not repeat the publish**. Run `npm view blasto@<version> dist.integrity` with the release version and compare it with the expected value in the run summary.
