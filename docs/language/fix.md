# Fix a bug with a local model

Three items cost $5 each. The shopping cart says **$8**. It added the price and the number of items. Our test says the total should be **$15**.

In the 0.3.0 source preview, one command can find that mistake, ask a local AI model for a change and test the answer. You decide whether Blasto can save it.

## Try it without installing a model

Use the [source checkout](https://github.com/blasto333/blasto) with Rust 1.88+, Cargo, a native linker and Node.js 22+. Run these commands from the project folder.

```sh
cargo build --release --locked
rustup target add wasm32-wasip1
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json
```

The last command uses a saved AI suggestion. It runs offline. Look for this change in the output.

```diff
- price + quantity
+ price * quantity
```

Blasto checks the new calculation with three carts, including an empty one. All three pass on your computer and in WebAssembly. The original file still contains the bug so you can try the next step.

## Ask a model for a fresh fix

Start [Ollama](https://ollama.com/) with a model you have installed locally. This example uses `qwen2.5-coder:7b`. Substitute your local model name if needed.

```sh
target/release/blasto fix examples/cart.blasto --model qwen2.5-coder:7b
```

- **Blasto** runs the tests first. If they all pass, it stops here.
- **The model** gets the function signature, its final calculation and the first failing test with the actual and expected answers. It gets one chance to suggest a replacement calculation.
- **Blasto** checks that the change fits the function and runs every original test again on both targets. It rejects edits to tests, unrelated code and suggestions that fail a check.

## Save a verified change

Add `--apply` to allow Blasto to save a passing change. Running the model again can produce a different suggestion. To save the exact example above, use the saved reply.

```sh
target/release/blasto fix examples/cart.blasto --reply examples/repair/cart-reply.json --apply
target/release/blasto run examples/cart.blasto
```

The program now prints `15`. Blasto saves an independent copy of the original in `examples/cart.blasto.bak`. Blasto refuses to overwrite an existing backup. Review the change and add tests for cases that matter to you. Passing three tests cannot guarantee a correct answer for every cart.

## For agents

When more than one helper is marked `!pure`, select one with `--function total`. Add `--json` for machine-readable results. A successful run reports `status`, `model_called` and `applied`. Use [offline replay](https://blasto.dev/docs/repair.md) for the exact reply format or [generation](https://blasto.dev/docs/generation.md) to fill a missing calculation.

The default server is Ollama on `127.0.0.1:11434`. For a local OpenAI-compatible server use `--provider openai` with `--model`. Its default port is `1234`. Use `--port` to change either port. Blasto connects to loopback only. Check whether your server forwards prompts before using private code. By default tests run compiled code on your computer. Use trusted programs and tools. The [Linux x64 SDK](https://blasto.dev/docs/sdk.md) adds `--isolate` for saved replies. This checks the proposal in Docker without contacting a model or saving any changes.
