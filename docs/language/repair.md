# Tests and offline repair

A test records the answer you expect. Here, doubling six should give twelve.

```blasto
fn twice(n: u32) -> u32 !pure { n * 2 }
test twice(6) == 12
test twice(0) == 0
fn main() { print(twice(6)) }
```

```output
12
```

Save this as `twice.blasto`. From the [source preview](https://blasto.dev/docs/quickstart.md), run `target/release/blasto test twice.blasto` to check both answers. The test runner skips `main`. Use `run` to print the result instead. Both commands check that the values being compared have the same type.

## Check a saved suggestion

[The shopping cart](https://github.com/blasto333/blasto/blob/main/examples/cart.blasto) adds $5 and 3 when it should multiply them. Run these commands separately. The first fails on purpose. The second checks a proposed fix without editing the file or contacting a model.

```sh
target/release/blasto test examples/cart.blasto
target/release/blasto replay examples/cart.blasto --function total --reply examples/repair/cart-reply.json
```

Replay needs Node.js 22+ and the Rust target installed by `rustup target add wasm32-wasip1`. All three tests should pass on both native and WebAssembly builds with the proposed change. To automate the model request or save the result, see [Fix a bug with a local model](https://blasto.dev/docs/fix.md).

With the Linux x64 SDK preview after 0.4.0, [reproduce the bug and check the fix in Docker](https://blasto.dev/docs/sdk.md). Add `--isolate` to either replay command. The container gets the selected file and optional saved answer. Neither step calls a model.

## Exchange a fix with an agent

Use `--json` without a reply to describe the first failure in a form a coding agent can read. Select one helper marked `!pure`. In the latest source, choose a plain name like `total`. The repair tools cannot target a namespaced helper such as `cart.total` or edit a file declaring records yet. Confirm the helper contributes to the bug.

```sh
target/release/blasto replay examples/cart.blasto --function total --json
```

```json
{
  "schema": 1,
  "id": "total.body",
  "rev": "709cf3fb2951249cfb836bc1d8a160c9cb13cc4cda3b62cc114b77ec12e34d94",
  "signature": "fn total(price: u32, quantity: u32) -> u32 !pure",
  "line": 3,
  "expression": "price + quantity",
  "failure": {"line": 6, "expr": "total(5, 3)", "got": "8", "want": "15"}
}
```

Keep `id` and `rev` unchanged and supply one expression on a single line in `replace`. Use ordinary characters without control codes or changes of text direction. The reply must be a UTF-8 JSON file of at most 16 KiB with exactly these three fields.

```json
{
  "id": "total.body",
  "rev": "709cf3fb2951249cfb836bc1d8a160c9cb13cc4cda3b62cc114b77ec12e34d94",
  "replace": "price * quantity"
}
```

The revision identifies the original file, including its line endings. On `stale`, read the latest file and request fresh context. On `regression` or `target_mismatch`, reject the suggestion and inspect the results. Use `--json` on the verification command to inspect `ok`, `tests`, `targets` and `applied` on success or `code` and `message` on errors.

Keep expected values independent of the function under test. Tests run real code, so use only trusted source files and tools.
