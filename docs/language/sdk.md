# Offline SDK for Linux x64

Use the optional **0.3.0 source preview SDK** to build on a Linux x64 machine with glibc and no existing Rust toolchain. The thin CLI uses the host's `rustc`. The SDK carries a pinned Rust 1.88 compiler, `rust-lld`, two target libraries and precompiled HTTP dependencies. Keep the extracted tree together. Coding agents can start with `AGENTS.md` and read individual chapters under `docs/language/` without a network connection. Its tools are specific to Blasto.

## Get the artifact

Before going offline, download `blasto-sdk-linux-x64` from a successful [Build offline SDK](https://github.com/blasto333/blasto/actions/workflows/sdk.yml) run on `main`. This manual workflow builds an archive outside the package registries. Unzip the Actions download, then run these commands alongside `SHA256SUMS`.

```sh
sha256sum -c SHA256SUMS
tar -xJf blasto-sdk-0.3.0-linux-x64.tar.xz
cd blasto-sdk-0.3.0-linux-x64
./bin/blasto doctor
```

Check for `Offline SDK: x86_64-unknown-linux-musl + wasm32-wasip1` and a successful native link. Use `./bin/blasto` throughout to avoid picking up another version from PATH.

## Verify a program

```sh
./bin/blasto check examples/web.blasto --json
./bin/blasto doc examples/web.blasto --json
./bin/blasto test examples/web.blasto --json
```

Require a successful exit and `ok: true` for each command. Inspect the `route` objects in `functions` for the paths, accepted query values and output fields. Expect five passing native tests.

## Choose the output

Native builds target `x86_64-unknown-linux-musl` by default. The SDK can also emit a WASI command. These builds work offline without installing Cargo, a C compiler or Node.js.

```sh
./bin/blasto build examples/web.blasto --target wasm32-wasip1 --release -o ./web.wasm
./bin/blasto build examples/web.blasto --emit=server --release -o ./web
./web --port 3000
```

The WASI command runs `main`. The native server exposes the [local GET routes](https://blasto.dev/docs/web.md) on `127.0.0.1`. Stop it with Ctrl+C. Node.js 22+ is a separate requirement for WASI tests and repair replay. It is absent from the SDK.
