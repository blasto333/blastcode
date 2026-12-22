# Blasto registry copy

**Release 0.5.0.** Use each section only after verifying that version on the corresponding registry. Packages can arrive at different times. If a channel still offers 0.4.0, [build from source](https://github.com/blastoinc/blasto#install-from-source) to try the new syntax.

## Project overview

Build a fast app and keep its business rules in tests. If an AI suggests a fix, try it on a copy before you accept it. Blasto 0.5.0 compiles TypeScript-style `.blasto` files through safe Rust to native code or WebAssembly. The 0.4.0 compiler cannot run the 0.5.0 examples.

Start with a single `.blasto` file. Use `blasto check` for diagnostics, `blasto run` to compile and run a project, and `blasto build` to save a native executable. WebAssembly commands target WASI Preview 1 and require the Rust `wasm32-wasip1` target and a compatible runtime.

[Source and installation guide](https://github.com/blastoinc/blasto#readme) · [Examples](https://github.com/blastoinc/blasto/tree/main/examples) · [Report an issue](https://github.com/blastoinc/blasto/issues) · [MIT license](https://github.com/blastoinc/blasto/blob/main/LICENSE)

### GitHub About

Build fast apps in a TypeScript-style language. Test an AI fix against your business rules on native and WebAssembly builds before you accept it.

**Website** [blasto.dev](https://blasto.dev)

**Topics**

`programming-language` `compiler` `rust` `webassembly` `wasi` `native-code` `ai-assisted-development` `coding-agents` `code-generation` `automated-program-repair` `cloudflare-workers`

### [Docker Hub](https://hub.docker.com/r/blastoinc/blasto)

**Short description**

Compile and run Blasto programs on Linux amd64 and arm64 with Rust and a native linker included.

**Overview**

Try Blasto 0.5.0 without installing Rust on your computer. This image runs the Blasto CLI as a non-root user. It includes everything needed to compile native Linux programs. Once Docker has pulled the image, compilation works offline.

Check the bundled toolchain with one command.

```sh
docker run --rm --network none blastoinc/blasto:0.5.0 doctor
```

### [npm](https://www.npmjs.com/package/blasto)

Install the Blasto compiler and CLI with npm. The package bundles native compilers for Linux x64 with glibc, Apple Silicon Macs and Windows x64. Use Node.js 22 or newer. To build programs, keep [Rust](https://rustup.rs/) 1.88 or newer and a native linker installed.

```sh
npm install --global blasto@0.5.0
blasto --version
blasto doctor
```

### [crates.io](https://crates.io/crates/blasto)

Use the [packaged Cargo README](crates/README.md) on crates.io. Build the Blasto compiler from source with Cargo. The CLI translates Blasto programs into Rust and can also emit Rust source or assembly. Install Rust 1.88 or newer, a C11 compiler and a native linker. Keep Rust and the linker installed to build programs.

```sh
cargo install blasto --version '=0.5.0' --locked
blasto --version
blasto doctor
```

### [Homebrew tap](https://github.com/blastoinc/blasto/blob/main/Formula/blasto.rb)

Install Blasto from the project's own tap on macOS or Linux. Homebrew verifies the source archive and supplies Rust. Native builds also need the system linker.

```sh
brew tap blastoinc/tap https://github.com/blastoinc/blasto.git
brew install blastoinc/tap/blasto
blasto --version
blasto doctor
```

### Windows x64 and WinGet

Check [GitHub Releases](https://github.com/blastoinc/blasto/releases) for the signed 0.5.0 MSI. To build programs, install Rust 1.88 or newer, the MSVC C++ build tools and the Windows SDK.

**After 0.5.0 appears in the WinGet catalog**, you can install it from PowerShell.

```powershell
winget install --id Blasto333.Blasto --exact --source winget --version 0.5.0
```

### First program

After installing Blasto, open a new terminal and run these commands in a directory without an existing `hello` folder.

```sh
blasto new hello
cd hello
blasto run
```

The program prints `Hello, Blasto!`.

## Suggested metadata for the next release

These snippets are proposals for future package updates. They do not change existing releases.

### npm package.json

```json
{
  "description": "Blasto compiler and CLI for native programs and WASI WebAssembly commands",
  "keywords": ["blasto", "compiler", "programming-language", "rust", "cli", "webassembly", "wasi"],
  "homepage": "https://blasto.dev",
  "bugs": "https://github.com/blastoinc/blasto/issues"
}
```

### crates.io Cargo.toml

```toml
description = "Compiler and CLI for Blasto, a typed language for native code and WASI WebAssembly"
keywords = ["compiler", "language", "cli", "webassembly", "wasi"]
categories = ["compilers", "command-line-utilities"]
repository = "https://github.com/blastoinc/blasto"
```

### Homebrew formula

```ruby
desc "Blasto compiler for native code and WebAssembly"
```

### WinGet metadata

Check the catalog with `winget show --id Blasto333.Blasto --exact --source winget` before announcing availability. Follow the [Windows packaging guide](https://github.com/blastoinc/blasto/tree/main/packaging/windows) for release checks.

```yaml
PackageName: Blasto
PackageUrl: https://github.com/blastoinc/blasto
License: MIT
ShortDescription: Blasto compiler for native code and WebAssembly
Description: >-
  Compile and run typed .blasto programs from the command line.
  The Windows x64 installer adds blasto to PATH.
  Native builds require Rust 1.88 or newer, MSVC C++ build tools and the Windows SDK.
Tags:
  - compiler
  - programming-language
  - rust
  - webassembly
  - wasi
```
