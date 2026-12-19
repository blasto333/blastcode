# Replay a one-cent pricing bug offline

[price.blasto](price.blasto) rounds the discount down before subtracting it. For 101 cents at 50% off, that leaves **51 cents**. The pricing rule rounds the final price down to **50 cents**. This prototype checks a [recorded replacement](reply.json) without calling a model, making network requests, editing files in place or deploying anything.

## Reproduce the failure

Use Rust 1.88+ with Cargo, a native linker, the `wasm32-wasip1` target and Node.js 22+. If needed, install the target with `rustup target add wasm32-wasip1` before going offline. From the repository root, build the CLI from this checkout.

```sh
cargo build --release --locked
target/release/blasto check examples/repair/price.blasto
target/release/blasto run examples/repair/price.blasto
target/release/blasto test examples/repair/price.blasto --json
```

`check` type-checks the program and its tests. `run` executes `main` and prints `51`. Only the last command runs the five top-level `test` comparisons. It exits nonzero as expected, reporting one failure. Add `--target wasm32-wasip1` to `test` for a WASI run.

## Review a proposed repair

```sh
target/release/blasto replay examples/repair/price.blasto --function due --json
target/release/blasto replay examples/repair/price.blasto --function due --reply examples/repair/reply.json --json
```

Replay always checks native and WASI. Offline mode is the default, so `--offline` is optional. The first command succeeds when it reproduces the bug. Its JSON request includes `schema`, `id`, `rev`, `signature`, `expression` and the first `failure` with `line`, `expr`, `got` and `want`.

The second command checks a reply containing exactly three fields.

- `id` selects `due.body`, the function's final expression.
- `rev` is the SHA-256 digest of the exact source bytes. Even a line-ending change invalidates the reply.
- `replace` supplies one expression. The recorded fix widens the multiplication to 64 bits and divides last.

Expect `ok: true` and `tests: 5`. Running the original file still prints `51`. To check more than the five examples, run `node tests/repair.mjs target/release/blasto`. It checks rejected replies and verifies the proposed calculation against 606 synthetic cases using an independent formula. Passing those cases does not prove correctness for every input.

**Use trusted sources and tools only.** Test processes start in temporary directories without inherited credentials. There is no OS sandbox. Trust the Rust toolchain, linker and Node.js installation before running this demo.
