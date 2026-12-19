# Compiler commands

Run `blasto --version` and `blasto --help` first. Use `blasto doctor` to check the host compiler and linker. A program goes in one UTF-8 `.blasto` file. Commands with an optional file default to `src/main.blasto` in the working directory.

```text
blasto new <directory>
blasto check [file] [--json]
blasto run [file] [--release]
blasto build [file] [--release] [-o path] [--emit=bin|asm|rust] [--target triple]
```

`new` creates a fresh project directory. `check` parses and type-checks without running the program. `run` compiles a temporary executable, runs it and removes it. `build` saves an artifact. The 0.3.0 source preview adds `doc`, `test`, `replay`, `serve` and `build --emit=server`.

## What needs to be installed?

- **Use the [Linux x64 SDK](https://blasto.dev/docs/sdk.md)** for offline development. It includes a compiler, linker, precompiled HTTP libraries and the WASI target. Use `./bin/blasto` for SDK commands.
- **Build from source** with Rust 1.88+, Cargo and a native linker. The CLI itself has no third-party Rust dependencies. Keep Rust on PATH for checking, documenting, compiling and testing programs.
- **Build a [local web server](https://blasto.dev/docs/web.md)** with the same tools. Cargo downloads the locked HTTP crates on the first build. After that you can set `CARGO_NET_OFFLINE=true` if all needed crates are cached.
- **Run a native executable** on a matching OS and processor with compatible system libraries. The compiled server includes its HTTP implementation. It runs without Blasto, Rust or Node.
- **Use Node.js 22+** for the npm launcher, WASI tests and repair replay. Install the `wasm32-wasip1` target for WASI builds, tests and replay.

## What does --release do?

Use `blasto run main.blasto` for quick edits. Add `--release` when you want an optimized program. The compiler asks Rust to optimize the machine code and strip debug information. Both modes check integer overflow. Optimization takes extra compilation time and the speedup depends on the program.

To time the program, build once and run the saved binary repeatedly. On macOS or Linux, use the following commands. On Windows the binary ends in `.exe`.

```sh
blasto build main.blasto --release
./target/blasto/release/main
```

## Choose an output

```sh
blasto build main.blasto --release --emit=asm -o target/main.s
blasto build main.blasto --emit=rust -o target/main.rs
rustup target add wasm32-wasip1
blasto build main.blasto --release --target wasm32-wasip1 -o target/main.wasm
```

- The default is `--emit=bin`. Without `-o` the output directory is `target/blasto/`, followed by the explicit target if supplied, then `debug/` or `release/`. A successful build replaces an existing destination.
- Use `--emit=asm` for assembly or `--emit=rust` to inspect translation. Rust emission skips backend type checking. Run `check` separately.
- A cross-build needs an installed Rust target and sometimes a linker. Run a `wasm32-wasip1` command in a WASI Preview 1 runtime. A browser needs a host for WASI imports.

## Read diagnostics

Read stdout as one JSON object and check the exit status. For example, save `fn main() { print(?) }` as `bad.blasto`. Running `blasto check bad.blasto --json` exits with status 1.

```json
{"ok":false,"code":"parse","file":"bad.blasto","line":1,"column":19,"message":"unresolved expression hole"}
```

Use `code` to choose the next step. Fix `parse` or `compile` errors in the source. For `usage` check flags, for `io` check paths, and for `toolchain` check installed tools. Some errors omit location fields or use `null`. Treat human-readable messages as hints. A successful check still needs a run or tests to confirm behavior.
