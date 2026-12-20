# Two ways to learn Blasto

Print `Shelf 4 - Art` in one line. The [direct guide](direct.md) shows the Blasto code. The [TypeScript guide](typescript.md) starts with familiar TypeScript and points out the few differences.

Both guides teach the same four library jobs, in the same order. The final Blasto programs are identical.

| Job | Shared syntax | Blasto detail |
| --- | --- | --- |
| Print a shelf label | A template string inside `console.log` | Use `u32` for a whole shelf number |
| Check availability | Assign a choice with `const` and `? :` | Both answers must have the same type |
| Convert weeks to days | Give a helper a result type and use `return` | Write `test(days(2) === 14);` for the test runner |
| Count returned books | Change a running total with `let`, `for...of` and `+=` | Give the counts the type `u32[]` |

TypeScript's `number` can represent values outside the range of `u32`. Blasto rejects out-of-range arguments and checks for arithmetic overflow.

## Make a pair of prompts offline

From the repository root, use Python 3.12 with its standard library. Try a request about the first example.

```sh
lab=benchmarks/open-model/guide-lab
python3 -I "$lab/generate.py" --task 'Print a shelf label like the first example.'
```

The command prints one JSON object with `direct` and `typescript` entries. Each has a `messages` pair. The system message contains the guide. The user message contains the same source-only instruction and your request. Omit `--task` to read one UTF-8 request from standard input, including any final newline. Empty requests fail.

The generator reads only the two guides and your request. It writes to standard output, never runs the request and makes no model or network calls. Each entry includes the byte count and SHA-256 of the system message in UTF-8 with LF line endings. These counts let you spot changes in length. Token counts depend on the tokenizer.

## Check the examples

These examples need the [development checkout after 0.4.0](../../../README.md#install-from-source). Use Rust 1.88 or newer with native build tools and Node.js 22.19 or newer. The first build and target installation may need a network connection.

```sh
lab=benchmarks/open-model/guide-lab
python3 -I "$lab/test_guides.py"
rustup target add wasm32-wasip1
cargo build --release --locked
target/release/blasto --version
python3 -I "$lab/verify.py" --blasto target/release/blasto
```

Review both Markdown files before running the verifier. It checks that the instructions, goals, arguments, Blasto programs and output blocks match. It checks each distinct program once, runs its inline tests where present and builds it for native and WASI. The loan example must keep `test(days(2) === 14);` and pass exactly one test on each target. Each run must exit successfully and print exactly the bytes shown, including the final newline. The verifier uses [Node's WASI runner](../../../tests/wasi.mjs) and temporary build directories. It never runs a prompt or a model reply.

To check the TypeScript examples too, pass `--tsc /path/to/tsc` on the last command. The verifier calls a local TypeScript compiler with `--strict --noEmit`. It never runs TypeScript or generated JavaScript.

[Verification notes](REVIEW.md) describe what these checks establish. No model has been compared here.
