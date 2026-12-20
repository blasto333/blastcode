# Fill a missing expression

Use `blasto generate` in the source preview to describe a missing calculation and check an answer. A saved reply works offline. The command leaves the source unchanged.

## Describe the result

In `examples/generation/quote.blasto`, a shop needs the total price for several identical items. The marker `?body` stands for the missing calculation.

```text
function quote(quantity: u32, price: u32): u32 {
    return ?body;
}

test(quote(2, 5) === 10);
test(quote(3, 4) === 12);
test(quote(0, 7) === 0);

function main(): void { console.log(quote(2, 5)); }
```

Use one marker per file, as the entire final expression of a helper that returns a value. Keep the marker out of comments and strings. Include at least one direct test with literal arguments. Every test in the file needs a literal expected value, so changing the helper cannot also change its expected answer.

In the source preview after 0.4.0, a [test range](https://blasto.dev/docs/#test-a-rule-across-several-prices) also supplies examples. Each public case for the selected helper goes into the request. Keep private rules in `--hidden-tests`. A model request larger than 64 KiB is rejected before it is sent.

## Request an answer

From the checkout root, use Rust 1.88+, Cargo and Node.js 22+. For verification, install the WebAssembly target with `rustup target add wasm32-wasip1` and have a native linker available.

```sh
cargo build --release --locked
target/release/blasto generate examples/generation/quote.blasto --function quote --json
```

Blasto type-checks the surrounding code with a temporary value. It runs neither the tests nor `main` at this step. The command prints one JSON request. Each `want` is the expected literal as source text.

```json
{
  "schema": 1,
  "id": "quote.body",
  "rev": "57435ff0ca877b41105b32b84d0541f113fab944561613cb6ecc2015e8a5c095",
  "line": 2,
  "signature": "function quote(quantity: u32, price: u32): u32",
  "expression": "?body",
  "examples": [
    {"line": 5, "expr": "quote(2, 5)", "want": "10"},
    {"line": 6, "expr": "quote(3, 4)", "want": "12"},
    {"line": 7, "expr": "quote(0, 7)", "want": "0"}
  ]
}
```

## Check a saved reply

Copy `id` and `rev` exactly. The revision is the SHA-256 digest of the original file bytes. Use the same three-field reply format as [offline repair](https://blasto.dev/docs/repair.md).

```json
{
  "id": "quote.body",
  "rev": "57435ff0ca877b41105b32b84d0541f113fab944561613cb6ecc2015e8a5c095",
  "replace": "quantity * price"
}
```

Supply one single-line expression using in-scope names, numbers, strings, arithmetic or checked integer conversions. In a proposed expression, only convert numbers. Leave text parsing in the surrounding program. Omit statements, comments, branches and helper calls.

```sh
target/release/blasto generate examples/generation/quote.blasto --function quote --reply examples/generation/reply.json --json
```

Blasto checks every original test on native and WASI builds. Success adds `ok: true`, `replace`, `tests: 3`, `targets: ["native", "wasm32-wasip1"]` and `applied: false` to the request. Review the expression before inserting it. The completed program prints `10`.

To try a local model in the preview, replace `--reply examples/generation/reply.json` with `--model` followed by an installed model name. Blasto asks local Ollama for a proposed calculation, then runs the same tests on both targets. The `generate` command has no `--apply` option.

You can also use [your saved model](https://blasto.dev/docs/connect.md) with `--configured`. A hosted model may incur charges.

For [a hosted model](https://blasto.dev/docs/fix.md), replace the saved reply option with `--remote openai --model MODEL_ID`, `--remote anthropic --model MODEL_ID` or `--remote gemini --model MODEL_ID`. Blasto sends the signature, blank calculation and direct examples for the selected function once. API charges may apply. Add `--hidden-tests examples/generation/quote.tests` to check four $5 tickets locally without including that example in the request.

On a nonzero exit, inspect `code` and `message`. For `stale`, request a fresh answer. For `no_tests` or `oracle`, check the examples and their expected values. For `regression`, the answer failed a test. Use trusted source and tools only. Tests run on your computer by default. The [Linux x64 SDK](https://blasto.dev/docs/sdk.md) supports `--isolate` with a saved reply.
