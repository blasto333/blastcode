# Offline SDK for Linux x64

Want to build and run Blasto without an internet connection? The **0.3.0 source preview SDK** includes the tools and examples for a Linux x64 computer with glibc.

## Get the artifact

While online, download `blasto-sdk-linux-x64` from a successful [Build offline SDK](https://github.com/blasto333/blasto/actions/workflows/sdk.yml) run on `main`. Unzip the download. In the folder with `SHA256SUMS`, verify the archive before extracting it.

```sh
sha256sum -c SHA256SUMS
tar -xJf blasto-sdk-0.3.0-linux-x64.tar.xz
cd blasto-sdk-0.3.0-linux-x64
./bin/blasto doctor
```

Check for `Offline SDK: x86_64-unknown-linux-musl + wasm32-wasip1` and a successful native link. Keep the folder together. Run `./bin/blasto` to select its compiler.

## Verify a program

Say hello, then count the seats for three guests and one staff member.

```sh
./bin/blasto run examples/hello.blasto
./bin/blasto run examples/tickets.blasto
```

```output
Hello, Blasto!
4
```

## Choose the output

Build a WebAssembly command and a [local web server](https://blasto.dev/docs/web.md) from the same file.

```sh
./bin/blasto build examples/web.blasto --target wasm32-wasip1 --release -o ./web.wasm
./bin/blasto build examples/web.blasto --emit=server --release -o ./web
./web --port 3000
```

The WebAssembly command runs `main` in a WASI runtime. The native server listens at `http://127.0.0.1:3000/`. Stop it with Ctrl+C.

Build a [Worker](https://blasto.dev/docs/worker.md) into a new folder with `./bin/blasto build examples/migration/cart.blasto --emit=worker --release -o cart-worker`. Creating these files works offline. Running the local web preview requires Wrangler.

## Offline checks for agents

Read `AGENTS.md` and the chapters in `docs/language/`. Check the web example before starting the server.

```sh
./bin/blasto check examples/web.blasto --json
./bin/blasto doc examples/web.blasto --json
./bin/blasto test examples/web.blasto --json
```

Require exit status 0 and `ok: true` for each command. Inspect `functions` for each `route` and its paths, inputs and output fields. Check the test results.

The SDK includes Rust 1.88, `rust-lld`, libraries for both targets and precompiled HTTP dependencies. Native builds default to `x86_64-unknown-linux-musl`. These commands need no separate Cargo, C compiler or Node.js installation. Install Node.js 22+ separately for WASI tests, `fix`, `generate` and `replay`.
