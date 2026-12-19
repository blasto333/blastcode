# 32 short Blasto writing tasks

A rain barrel starts with 1 liter. Add 4 liters at a time until it has at least 10. The total goes from 1 to 5 to 9 to 13, so the program should print `13`.

[Try the tasks](tasks.json). Each group has eight requests and each request has five different inputs.

| Group | What to practice |
| --- | --- |
| `formatting` | Put spaces, quotes and line breaks in the right places. |
| `conditions` | Choose what to print, including at a boundary. |
| `loops` | Repeat steps, search a list or stop once a goal is met. |
| `helpers` | Write a pure function and call it from `main`. |

Use these tasks for evaluation only. Keep them out of training. Give the writer only the `task` field from each row. As in [cards-writing.json](../cards-writing.json), `source` is a reference answer, `params` lists the input types in order and each case pairs argument strings with the expected output before the final newline. The `helper` field names the required function. A `loop` value of `true` marks requests that need a loop. Both trigger a check of the generated source during scoring.

## Check the answers locally

Use the development checkout for features such as printing several values together. From the repository root, use Rust 1.88 or later, Python 3.12 and Node.js 22 or later.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
python3 -I benchmarks/open-model/fresh-writing-v2/verify.py --blasto target/release/blasto
```

The check rejects repeated inputs within a task and duplicate prompts or source after trimming outer whitespace, including matches in the three training files. It uses the [shared verifier](../verify_data.py) to build the reviewed references and compare exact output on all 160 inputs on both native and WASI. It makes no model calls.

When reviewing a solution, also check the argument types and order, that each requested loop does the work and that `main` calls the required `!pure` helper with the requested signature. Output alone cannot show those details.
