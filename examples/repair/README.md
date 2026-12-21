# Fix a shopping cart

Three $5 items should cost **$15**. The [cart](../cart.blasto) adds 5 and 3 and returns **$8**. The test `total(5, 3) === 15` records the shop’s expected total and catches the $7 undercharge.

An AI assistant suggested multiplying price by quantity. Try its [saved answer](cart-reply.json) without calling a model. Run these commands from the root of the Blasto 0.5.0 checkout with Rust 1.88+, a native linker and Node.js 22+.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json
```

Blasto tries the change on a temporary copy. It checks the $15 order, an empty cart and a single $8 item. All three tests should pass on native and WebAssembly builds. The original stays unchanged.

Add `--hidden-tests examples/repair/cart.tests` to check that four $5 items cost $20. Blasto keeps this example out of model requests. Check the [hosted model instructions](../../docs/language/fix.md#use-a-hosted-model) if you prefer OpenAI, Anthropic or Gemini. API charges may apply.

For a fresh local suggestion, start Ollama and replace `--reply examples/repair/cart-reply.json` with `--model` and the name of an installed model. Blasto only asks the model if a test fails. Add `--apply` to save a passing change and keep a backup. See the [walkthrough](../../docs/language/fix.md) and [agent reply format](../../docs/language/repair.md).

The [empty cart](../empty-cart.blasto) checks a rule across 16 prices. See [how a rule protects a fix](../../docs/language/fix.md#keep-a-rule-during-a-fix). Leave the original cart alone so its saved reply still matches.

To try a verified change in a running local server, see [counting seats](../../docs/language/web.md#try-a-fix-on-your-computer).

## Regression tests

[price.blasto](price.blasto) and [reply.json](reply.json) cover a separate rounding issue. `node tests/repair.mjs target/release/blasto` checks rejected suggestions and 606 pricing cases. Run tests only with trusted sources and tools.
