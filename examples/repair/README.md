# Fix a shopping cart

For a separate example that lets you try a verified change in a running local server, see [counting seats](../../docs/language/web.md#try-a-fix-on-your-computer). It requires a current source build.

Three $5 items should cost $15. The [cart](../cart.blasto) adds 5 and 3 and gets $8. An AI assistant suggested multiplying them. Check its [saved answer](cart-reply.json) from the repository root with Rust 1.88+, a native linker and Node.js 22+.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json
```

Blasto tries the change on a temporary copy. All three tests should pass on native and WebAssembly builds. The original stays unchanged.

Add `--hidden-tests examples/repair/cart.tests` for a fourth cart. Check the [hosted model instructions](../../docs/language/fix.md#use-a-hosted-model) if you prefer OpenAI, Anthropic or Gemini. API charges may apply.

For a fresh local suggestion, start Ollama and replace `--reply examples/repair/cart-reply.json` with `--model` and the name of an installed model. Blasto only asks the model if a test fails. Add `--apply` to save a passing change and keep a backup. See the [walkthrough](../../docs/language/fix.md) and [agent reply format](../../docs/language/repair.md).

After 0.4.0, the [empty cart](../empty-cart.blasto) checks a rule across 16 prices. See [how a rule protects a fix](../../docs/language/fix.md#keep-a-rule-during-a-fix). Leave the original cart alone so its saved reply still matches.

## Regression tests

[price.blasto](price.blasto) and [reply.json](reply.json) cover a separate rounding issue. `node tests/repair.mjs target/release/blasto` checks rejected suggestions and 606 pricing cases. Run tests only with trusted sources and tools.
