# Tests and offline repair

Use the **Blasto 0.3.0 source preview**. From the checkout root, build with `cargo build --release --locked` using Rust 1.88+, Cargo and a native linker. Replay and WASI tests also require Node.js 22+ on PATH and the Rust `wasm32-wasip1` target. Install the target with `rustup target add wasm32-wasip1` before going offline.

## Declare tests

Place comparisons at file scope alongside functions. The semicolon is optional. Both expressions must have the same type. Keep expected values independent of the helper under test.

```text
test-declaration = "test" expression "==" expression [ ";" ]
```

```blasto
fn twice(n: u32) -> u32 !pure { n * 2 }
test twice(6) == 12
test twice(0) == 0
fn main() { print(twice(6)) }
```

```output
12
```

Every file needs `fn main()`. Ordinary `check`, native builds and `run` type-check comparisons without executing them. The output above comes from `run`. The test runner skips `main` and evaluates comparisons in source order.

## Run and inspect

```text
blasto test [file] [--json] [--release] [--target wasm32-wasip1]
blasto replay [file] --function name [--reply file.json] [--json] [--offline]
```

Both commands default to `src/main.blasto`. Tests default to a native debug build. Replay always runs optimized native and WASI builds. Omit `--target` and `--release` for replay. Offline mode is always active.

Run these commands separately. The fixture deliberately fails one comparison, so the first command exits 1.

```sh
target/release/blasto test examples/repair/price.blasto --json
target/release/blasto replay examples/repair/price.blasto --function due --json
target/release/blasto replay examples/repair/price.blasto --function due --json --reply examples/repair/reply.json
```

Read one JSON object from stdout. A completed test run returns `schema`, `ok`, `tests` and `failures`. Each failure includes a one-based line, the left expression and both values as strings. An empty failure list means success.

## Generate a reply

Select a helper explicitly marked `!pure`. Replay without a reply exits 0 when both targets agree on every result and at least one test fails. Its request identifies the selected final expression and the first failing test. These have separate line numbers. Confirm the selected helper actually contributes to the failure. The request has no `ok` field.

```json
{
  "schema": 1,
  "id": "due.body",
  "rev": "2d5e1da3cbaea2a361b7be5fa801b87b05c9ba25f340786087a15befc7306e85",
  "signature": "fn due(cents: u32, pct: u8) -> u32 !pure",
  "line": 4,
  "expression": "cents - checked_u32((u64(cents) * u64(pct)) / 100)",
  "failure": {"line": 7, "expr": "due(101, 50)", "got": "51", "want": "50"}
}
```

Return a UTF-8 JSON file of at most 16 KiB with exactly three unique string fields. Copy `id` and `rev` unchanged. The revision is the lowercase SHA-256 digest of the exact source bytes, including line endings.

```json
{
  "id": "due.body",
  "rev": "2d5e1da3cbaea2a361b7be5fa801b87b05c9ba25f340786087a15befc7306e85",
  "replace": "checked_u32((u64(cents) * (100 - u64(pct))) / 100)"
}
```

Supply a single type-correct expression using literals, in-scope names, parentheses, unary minus, arithmetic (`+ - * / %`) and integer conversions. Exclude comments, helper calls, statements and trailing semicolons.

## Verify and handle failures

Replay requires every comparison to pass on both targets with unchanged expected values. Success adds `ok: true`, `replace`, `tests`, `targets` and `applied: false` to the request. Keep the candidate for review. Blasto makes no model calls or network requests and never applies or deploys the edit.

For nonzero exits, inspect `failures` for comparisons or `code` and `message` for errors.

- `usage`, `scope` — Check flags, helper name, `!pure` and reply ID.
- `no_tests`, `no_failure` — Supply a reproducible failing comparison.
- `stale` — Discard the proposal and request fresh context.
- `reply`, `expression` — Correct the file format or narrow the replacement.
- `parse`, `compile`, `runtime` — Check syntax, types, overflow, division and timeouts.
- `regression`, `target_mismatch` — Reject the candidate and compare results on both targets.
- `toolchain`, `io` — Inspect installed tools, paths and output limits.

Run only trusted sources and toolchains. Test child processes use temporary directories, cleared environments, a five-second execution limit and 1 MiB per output stream. There is no OS sandbox. Passing tests covers only the declared cases. Run `node tests/repair.mjs target/release/blasto` to verify rejection behavior and 606 independent pricing cases on both targets.
