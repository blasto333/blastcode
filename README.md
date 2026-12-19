# Blasto

[Why Blasto?](GOALS.md) · [Try it in your browser](https://blasto.dev/#examples) · [Engineering plan](PLAN.md)

**An AI-native language built for speed.** We’re designing Blasto so you can give a coding agent a performance target, let it optimize one function and verify the speedup on your own hardware. Once compiled, the program runs without the model.

**Try the 0.2.0 compiler.** Build native executables or WebAssembly, inspect optimized assembly and get machine-readable diagnostics. The compiler translates a small typed language into safe Rust. Model-assisted optimization and repair are [on the roadmap](PLAN.md#5-generation-and-automatic-repair).

## Run a single file

With the [compiler built from source](#install-from-source), save this as `main.blasto` in any directory.

```text
fn main() {
    print("Hello, Blasto!")
}
```

```sh
blasto main.blasto
```

This compiles and runs the file without creating a project. Use `blasto main.blasto --release` for an optimized build. Published versions through 0.2.0 use `blasto run main.blasto`. Both forms work in the source build.

## Install with Cargo

Blasto source files use `.blasto`. A new project starts at `src/main.blasto`.

With [Rust](https://rustup.rs/) 1.88+ and a native linker installed, run the following in a fresh directory.

```sh
cargo install blasto --version 0.2.0 --locked
blasto doctor
blasto new hello
cd hello
blasto run
```

The program prints `Hello, Blasto!`. The CLI uses Rust to compile user programs. Keep Rust installed after installing Blasto.

## Install with npm or Homebrew

Blasto [0.1.0 is on npm](https://www.npmjs.com/package/blasto). Use Node.js 22+ on Linux x64 with glibc, macOS Apple Silicon or Windows x64. Install Rust and the linker described below to build programs.

```sh
npm install --global blasto
blasto doctor
```

On macOS or Linux, the project's [Homebrew tap](packaging/homebrew/) builds from a checksum-verified source archive and depends on Rust.

```sh
brew tap blasto333/tap https://github.com/blasto333/blasto.git
brew install blasto333/tap/blasto
blasto doctor
```

## Run with Docker

The 0.2.0 [Docker Hub image](https://hub.docker.com/r/blasto333/blasto) includes the CLI, Rust and a native linker for Linux amd64 and arm64. It runs as a non-root user. No Docker Hub login is required.

```sh
docker run --rm --network none blasto333/blasto:0.2.0 doctor
```

From a checkout of this repository, use a Linux or macOS shell to mount the examples read-only at `/work`.

```sh
docker run --rm --network none \
  -v "$PWD:/work:ro" blasto333/blasto:0.2.0 run examples/hello.blasto
```

See the [multi-architecture example](examples/docker/) to package a compiled application for both Linux architectures. Use the version tag for repeatable builds. The [manual publishing workflow](.github/workflows/docker.yml) also updates `latest`.

## Install from source

Install [Rust](https://rustup.rs/) 1.88 or newer with Cargo and a host linker. On Linux use the distribution's C build tools, on macOS use Xcode Command Line Tools, and on Windows use the MSVC C++ build tools and Windows SDK. Run these commands in a checkout of this repository.

```sh
cargo install --locked --path .
blasto doctor
blasto new hello
cd hello
blasto check
blasto run
```

The last line prints `Hello, Blasto!`. If your shell cannot find `blasto`, add Cargo's bin directory to PATH. A compiled native application runs without Cargo or rustc, subject to the usual system libraries.

The executable is **blasto**. Source files use the `.blasto` extension. For build and release details, see the [distribution plan](PLAN.md#11-installation-and-package-manager-rollout).

## Build and inspect

```text
fn due(cents: u32, pct: u8) -> u32 !pure {
    checked_u32((u64(cents) * (100 - u64(pct))) / 100)
}

fn main() {
    print(due(101, 50))
}
```

This prints `50`. The [full example](examples/discount.blasto) also tests a price large enough to overflow a 32-bit multiplication.

From the repository root after installation:

```sh
blasto check examples/discount.blasto --json
blasto run examples/discount.blasto --release
blasto build examples/discount.blasto --release
blasto build examples/discount.blasto --release --emit=asm -o target/discount.s
blasto build examples/discount.blasto --emit=rust -o target/discount.rs
```

Without a filename the CLI reads `src/main.blasto`. By default, builds go to `target/blasto/[target/]<debug|release>/`. Use `-o` to choose an output file. Successful builds replace the previous output. Failed builds leave it intact. Rust source emission stops before type checking. Use `check` to run the backend checks.

For a WebAssembly command with WASI Preview 1, install the target and run the module under a compatible runtime such as Wasmtime.

```sh
rustup target add wasm32-wasip1
blasto build examples/hello.blasto --target wasm32-wasip1 --release -o target/hello.wasm
wasmtime target/hello.wasm
```

Cross-compilation uses a built-in Rust target triple and requires the corresponding target libraries and, for some outputs, a linker. Browser and Cloudflare Workers bindings are future work.

## What this preview supports

- One file and one `fn main()`. Use immutable `let` bindings, `print(value)`, `//` comments and typed helper functions. A helper returns its final expression and cannot print. The optional `!pure` marker documents that restriction.
- Literal strings of type `str`, fixed-width signed and unsigned integers from 8 to 64 bits, parentheses and integer arithmetic with `+ - * / %`. The backend infers unconstrained integers as i32. Both `u32(x)` and `checked_u32(x)` check the conversion. Overflow, division by zero and invalid conversions fail compilation or stop the program, including in release builds.
- `check --json` returns a single JSON object and a failing exit status for errors. The parser reports source lines and columns. Backend diagnostics use the source line of the corresponding declaration or statement and can include generated identifiers.
- This is an early compiler. There is no project dependency resolver, general ownership checker, web server, source importer or model-assisted repair engine yet. Treat source as trusted when running programs. See [PLAN.md](PLAN.md) for the longer-term design.

## Website

The [blasto.dev site](https://blasto.dev/) runs three Blasto examples in the browser and shows their generated Rust. The [Cloudflare configuration](website/wrangler.jsonc) targets Workers Static Assets. Follow the [local build guide](website/README.md) to generate and verify the WebAssembly files before deployment.

## Installers and testing

See [registry descriptions and examples](packaging/REGISTRY-COPY.md) for package details.

| Channel | Development status |
| --- | --- |
| [Native builds](packaging/release/) | Versioned archives and SHA-256 checksums for Linux x64 glibc, Apple Silicon and Windows x64 |
| [crates.io](https://crates.io/crates/blasto) | Install with `cargo install blasto --version 0.2.0 --locked`. |
| [npm](packaging/npm/) | The npm release is still at 0.1.0. Use Cargo or Homebrew for 0.2.0. |
| [Homebrew](packaging/homebrew/) | Install from the pinned source formula in this repository |
| [Docker Hub](https://hub.docker.com/r/blasto333/blasto) | Public Linux amd64 and arm64 images with the native build tools |
| [MSI and WinGet](packaging/windows/) | WiX installer and manifest generator. [Windows signing](packaging/windows/SIGNING.md) requires a verified individual profile before public release. |

To develop locally, run the following from the checkout. The compiler has no third-party Rust dependencies. The npm test uses Node.js 22+ and npm with a fresh offline cache. On Windows use `target/release/blasto.exe`.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
node packaging/npm/smoke.mjs target/release/blasto
```

Tests include 606 discount calculations checked against an independent integer formula. The [migration example](examples/migration/) compares the same rule in PHP, native Blasto and WebAssembly. The [build workflow](.github/workflows/build.yml) prepares artifacts for review. Maintainers can [rehearse or publish a release](packaging/release/README.md) from GitHub Actions.

## License

Blasto is available under the [MIT License](LICENSE). The website fonts retain their bundled licenses.
