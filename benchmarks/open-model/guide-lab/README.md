# Two ways to learn Blasto

How do you print `Shelf 4 - Art`? The [direct guide](direct.md) builds the label one piece at a time. The [TypeScript guide](typescript.md) starts with a familiar template literal and shows where to put the commas and spaces in Blasto.

Both guides teach the same four library jobs, in the same order.

| Job | Direct explanation | TypeScript starting point |
| --- | --- | --- |
| Print a shelf label | Keep spaces inside quoted pieces of a line | Split a template literal into arguments to `print` |
| Check availability | Choose a value with `if` and `else` | Translate the conditional operator `? :` |
| Convert weeks to days | End a helper with its answer and check it with `test` | Drop `return` and the final semicolon from the calculation |
| Count returned books | Update a running total with `let mut` | Change `for...of` to `for … in` and mark the total as mutable |

The direct guide gives a reader one syntax to copy. The second lets someone who knows TypeScript reuse a familiar idea, with a risk of carrying over syntax such as `return`. The examples agree for the inputs shown. TypeScript's `number` also covers values outside Blasto's `u32` range.

## Make a pair of prompts offline

From the repository root, use Python 3.12 with its standard library. Try a request about the first example.

```sh
lab=benchmarks/open-model/guide-lab
python3 -I "$lab/generate.py" --task 'Print a shelf label like the first example.'
```

The command prints one JSON object with `direct` and `typescript` entries. Each has a `messages` pair. The system message contains the guide. The user message contains the same source-only instruction and your request. Omit `--task` to read one UTF-8 request from standard input, including any final newline. Empty requests fail.

The generator reads only the two guides and your request. It writes to standard output, never runs the request and makes no model or network calls. Each entry includes the byte count and SHA-256 of the system message in UTF-8 with LF line endings. These counts let you spot changes in length. Token counts depend on the tokenizer.

## Check the examples

The list loop and multi-part print need the [development checkout after 0.4.0](../../../README.md#install-from-source). Use Rust 1.88 or newer with native build tools and Node.js 22.19 or newer. The first build and target installation may need a network connection.

```sh
lab=benchmarks/open-model/guide-lab
python3 -I "$lab/test_guides.py"
rustup target add wasm32-wasip1
cargo build --release --locked
target/release/blasto --version
python3 -I "$lab/verify.py" --blasto target/release/blasto
```

Review both Markdown files before running the verifier. It checks that the instructions, goals, arguments, Blasto programs and output blocks match. It checks each distinct program once, runs its inline tests where present and builds it for native and WASI. The loan example must keep `test days(2) == 14` and pass exactly one test on each target. Each run must exit successfully and print exactly the bytes shown, including the final newline. The verifier uses [Node's WASI runner](../../../tests/wasi.mjs) and temporary build directories. It never runs a prompt or a model reply.

[Verification notes](REVIEW.md) describe what these checks establish. No model has been compared here.
