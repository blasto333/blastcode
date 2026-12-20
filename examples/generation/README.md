# Fill in a missing calculation

Two tickets at five dollars each cost ten dollars. [quote.blasto](quote.blasto) describes this with `test(quote(2, 5) === 10);`. The function leaves its calculation blank using `?body`.

Use the source preview with Rust 1.88+, Cargo, a native linker and Node.js 22+. From the repository root, prepare the compiler and WebAssembly target.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
```

First, ask Blasto what the missing expression needs to do.

```sh
target/release/blasto generate examples/generation/quote.blasto --function quote --json
```

The request contains the function signature, three examples and a revision identifying this file. The [saved reply](reply.json) proposes `quantity * price`. Check that answer offline.

```sh
target/release/blasto generate examples/generation/quote.blasto --function quote --reply examples/generation/reply.json
```

Expect three passing tests on native and three on WASI. Add `--hidden-tests examples/generation/quote.tests` for one more example that stays out of the model request. Blasto leaves the file unchanged. To try the completed program, copy the file, replace `?body` with `quantity * price` and run the copy. It prints `10`.

The example uses a recorded answer. No model account or network request is needed after setup. In the preview, you can also replace the `--reply` option and path with `--model` followed by an installed model name. Blasto asks local Ollama to fill the gap and runs the same tests. See the [generation reference](../../docs/language/generation.md) for the reply format and checks.
