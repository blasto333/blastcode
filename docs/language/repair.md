# Tests and offline repair

A test records the answer you expect. Here, doubling six should give twelve.

```blasto
function twice(n: u32): u32 { return n * 2; }
test(twice(6) === 12);
test(twice(0) === 0);
function main(): void { console.log(twice(6)); }
```

```output
12
```

Save this as `twice.blasto`. From the [source preview](https://blasto.dev/docs/quickstart.md), run `target/release/blasto test twice.blasto` to check both answers. The test runner skips `main`. Use `run` to print the result instead. Both commands check that the values being compared have the same type.

In the source preview, a program can [read a number from text](https://blasto.dev/docs/#read-a-number-from-text). A suggested replacement can only convert numbers. Keep text parsing outside the expression you ask the model to fix.

## Check a saved suggestion

[The shopping cart](https://github.com/blasto333/blasto/blob/main/examples/cart.blasto) adds $5 and 3 when it should multiply them. Run these commands separately. The first fails on purpose. The second checks a proposed fix without editing the file or contacting a model.

```sh
target/release/blasto test examples/cart.blasto
target/release/blasto replay examples/cart.blasto --function total --reply examples/repair/cart-reply.json
```

Replay needs Node.js 22+ and the Rust target installed by `rustup target add wasm32-wasip1`. All three tests should pass on both native and WebAssembly builds with the proposed change. To automate the model request or save the result, see [Fix a bug with a local model](https://blasto.dev/docs/fix.md).

With the Linux x64 SDK preview after 0.4.0, [reproduce the bug and check the fix in Docker](https://blasto.dev/docs/sdk.md). Add `--isolate` to either replay command. The container gets the selected file and optional saved answer. Neither step calls a model.

## Catch a shortcut

Three $7 items cost $21. A program that always answers `21` passes that test. Try two $4 items and the mistake shows up. The right answer is $8.

In the latest source after 0.4.0, [try five bugs](https://github.com/blasto333/blasto/blob/main/benchmarks/README.md#check-50-repairs-offline) without a model. Use Python 3.9+, Node.js 22+ and a source build with the WASI target installed. From the repository root, run this command.

```sh
python3 benchmarks/repairs.py --quick
```

Look for `"hidden_regression": 5` and `"verified": 5`. Five shortcuts passed the first test and failed on extra examples. Five correct formulas passed both builds. Omit `--quick` to try 50 bugs. This checks the tests themselves. It tells us nothing yet about how often an AI can solve the bugs.

## Ask for a suggestion between two checks

You can stop and read the failed test before asking a local model for help. Only the middle command talks to the model. No command edits the program.

Use the [Linux x64 SDK](https://blasto.dev/docs/sdk.md) with the pinned Docker image ready, Node.js 22+ on your computer and a trusted local Ollama server. Install `qwen2.5-coder:7b` in Ollama first or use another installed model. Check for `blasto propose` in `./bin/blasto --help`. From the extracted kit, run each step separately in the same terminal. Stop if a command fails.

**1. See the mistake.** Run the tests in Docker. Read the report before sharing it. It should show that three $5 items cost $8 instead of $15.

```sh
work=$(mktemp -d)
./bin/blasto replay examples/cart.blasto --function total --isolate --json > "$work/report.json"
cat "$work/report.json"
```

**2. Ask for one idea.** This sends the selected function signature, formula and failing example to the local model. A possible reply changes `price + quantity` to `price * quantity`. The suggestion has not been tested yet.

```sh
./bin/blasto propose examples/cart.blasto --function total --request "$work/report.json" --model qwen2.5-coder:7b --json > "$work/reply.json"
cat "$work/reply.json"
```

**3. Check the answer.** Blasto tests the suggestion in a fresh container. The model has no part in deciding whether it passes.

```sh
./bin/blasto replay examples/cart.blasto --function total --reply "$work/reply.json" --isolate --json
```

Require exit status 0, `"ok":true`, `"tests":3` and `"applied":false` for this example. A model may give a wrong answer. On `regression`, discard it. On `stale`, start over from the current file. To try a fourth cart the model hasn’t seen, use `fix --reply` with `--hidden-tests examples/repair/cart.tests --isolate`.

### What the agent may send

- Use a direct failing test of a single value-returning helper with integer arguments and an integer answer. Keep the formula simple and on one line. The source limit is 256 KiB and the report limit is 64 KiB.
- `propose` checks the source revision, selected expression, call and expected answer before asking. It cannot tell whether the reported result actually happened. Use a report you trust. Only `replay` runs the tests in this workflow.
- `propose` defaults to Ollama on `127.0.0.1:11434`. For a local OpenAI-compatible server add `--provider openai`. Its default port is `1234`. Choose a different local port with `--port`. Use a server you trust to keep the request local.
- A successful proposal prints just `id`, `rev` and `replace` as JSON. Check the exit status before using that file. Treat it as unverified. This command has no hosted provider, saved configuration, edit or pull request option.

## Exchange a fix with an agent

Keep a saved reply small. Put only the replacement expression in `replace`. For a direct model call, Blasto can also extract the expression from an exact copy of the function signature followed by one `return` statement. A different signature, extra statements or added tests are rejected. The original tests still decide whether the suggestion passes.

Use `--json` without a reply to describe the first failure in a form a coding agent can read. Select one helper that returns a value. In the latest source, choose a plain name like `total`. The repair tools cannot target a namespaced helper such as `cart.total` or edit a file declaring records yet. Confirm the helper contributes to the bug.

```sh
target/release/blasto replay examples/cart.blasto --function total --json
```

```json
{
  "schema": 1,
  "id": "total.body",
  "rev": "b4a7195251fcce33f8a8d21ce5d4de3308cca0227a6d2b7ecdf09f58246b1561",
  "signature": "function total(price: u32, quantity: u32): u32",
  "line": 3,
  "expression": "price + quantity",
  "failure": {"line": 6, "expr": "total(5, 3)", "got": "8", "want": "15"}
}
```

Keep `id` and `rev` unchanged and supply one expression on a single line in `replace`. Use ordinary characters without control codes or changes of text direction. The reply must be a UTF-8 JSON file of at most 16 KiB with exactly these three fields.

```json
{
  "id": "total.body",
  "rev": "b4a7195251fcce33f8a8d21ce5d4de3308cca0227a6d2b7ecdf09f58246b1561",
  "replace": "price * quantity"
}
```

The revision identifies the original file, including its line endings. On `stale`, read the latest file and request fresh context. On `regression` or `target_mismatch`, reject the suggestion and inspect the results. Use `--json` on the verification command to inspect `ok`, `tests`, `targets` and `applied` on success or `code` and `message` on errors.

Keep expected values independent of the function under test. Tests run real code, so use only trusted source files and tools.
