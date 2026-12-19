# Blastcode

**Compiler preview · 0.1.0** — Compile a small, typed language into a native executable, inspect its assembly or build a WebAssembly command. The `blastc` CLI parses Blastcode and emits safe Rust. It runs the local Rust compiler without a network service, model or package downloads.

```text
fn due(cents: u32, pct: u8) -> u32 !pure {
    checked_u32((u64(cents) * (100 - u64(pct))) / 100)
}

fn main() {
    print(due(101, 50))
}
```

This prints `50`. The [full example](examples/discount.blast) also tests a price large enough to overflow a 32-bit multiplication.

## Install from source

Install [Rust](https://rustup.rs/) 1.88 or newer with Cargo and a host linker. On Linux use the distribution's C build tools, on macOS use Xcode Command Line Tools, and on Windows use the MSVC C++ build tools and Windows SDK. Run these commands in a checkout of this repository.

```sh
cargo install --locked --path .
blastc doctor
blastc new hello
cd hello
blastc check
blastc run
```

The last line prints `Hello, Blastcode!`. If your shell cannot find `blastc`, add Cargo's bin directory to PATH. A compiled native application runs without Cargo or rustc, subject to the usual system libraries.

The command is **blastc**. The Homebrew formula `blast` and the npm packages `blast` and `blastcode` belong to other projects. This preview does not install a global `blast` alias.

## Build and inspect

From the repository root after installation:

```sh
blastc check examples/discount.blast --json
blastc run examples/discount.blast --release
blastc build examples/discount.blast --release
blastc build examples/discount.blast --release --emit=asm -o target/discount.s
blastc build examples/discount.blast --emit=rust -o target/discount.rs
```

Without a filename the CLI reads `src/main.blast`. By default, builds go to `target/blast/[target/]<debug|release>/`. Use `-o` to choose an output file. Successful builds replace the previous output. Failed builds leave it intact. Rust source emission stops before type checking. Use `check` to run the backend checks.

For a WebAssembly command with WASI Preview 1, install the target and run the module under a compatible runtime such as Wasmtime.

```sh
rustup target add wasm32-wasip1
blastc build examples/hello.blast --target wasm32-wasip1 --release -o target/hello.wasm
wasmtime target/hello.wasm
```

Cross-compilation uses a built-in Rust target triple and requires the corresponding target libraries and, for some outputs, a linker. Browser and Cloudflare Workers bindings are future work.

## What this preview supports

- One file and one `fn main()`. Use immutable `let` bindings, `print(value)`, `//` comments and typed helper functions. A helper returns its final expression and cannot print. The optional `!pure` marker documents that restriction.
- Literal strings of type `str`, fixed-width signed and unsigned integers from 8 to 64 bits, parentheses and integer arithmetic with `+ - * / %`. The backend infers unconstrained integers as i32. Both `u32(x)` and `checked_u32(x)` check the conversion. Overflow, division by zero and invalid conversions fail compilation or stop the program, including in release builds.
- `check --json` returns a single JSON object and a failing exit status for errors. The parser reports source lines and columns. Backend diagnostics use the source line of the corresponding declaration or statement and can include generated identifiers.
- This is an early compiler. There is no project dependency resolver, general ownership checker, web server, source importer or model-assisted repair engine yet. Treat source as trusted when running programs. See [PLAN.md](PLAN.md) for the longer-term design.

## Installers and testing

The repository contains staging tools for the following channels. No public package-manager release is available from this project yet.

| Channel | Development status |
| --- | --- |
| [Native builds](packaging/release/) | Versioned archives and SHA-256 checksums for Linux x64 glibc, Apple Silicon and Windows x64 |
| [npm](packaging/npm/) | Build local tarballs, then install the matching platform package and launcher offline |
| [Homebrew](packaging/homebrew/) | Generate the tap formula from the Linux and macOS release archives |
| [MSI and WinGet](packaging/windows/) | WiX installer and smoke test, plus a manifest generator for signed release files |

To develop locally, run the following from the checkout. The compiler has no third-party Rust dependencies. The npm test uses Node.js 22+ and npm with a fresh offline cache. On Windows use `target/release/blastc.exe`.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
node packaging/npm/smoke.mjs target/release/blastc
```

Tests include 606 discount calculations checked against an independent integer formula. The [build workflow](.github/workflows/build.yml) prepares artifacts for review. Only a matching version tag can trigger a draft release.
