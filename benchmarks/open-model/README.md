# Can a small model write Blasto?

**[TypeScript-style Blasto compared with TypeScript](typescript/)** uses six small models to read, write and repair programs. On the first run both languages scored 11/48 reading. Blasto solved 13/48 writing tasks on both Linux and WASI. TypeScript was only checked statically. See the study for signatures, compile rates, speed, token counts and the repairs that failed an extra check.

Use the [current fixtures](evaluation/) for new runs and [these separate training programs](training-v2/) for practice. The reports below describe earlier experiments. Their saved replies, prompts and scores preserve the original evidence. To reproduce the original collection commands, use the [pre-migration snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model).

**[Pick a test recipe](RECIPES.md)** for reading, writing, fixing a bug or training a small model. [Check multiline answers and file choices](lines/).

## Earlier experiments

[Compare six small models](compact/), [choose a benchmark in GitHub Actions](compact/ACTIONS.md) or [review the 16 syntax experiments](compact/SYNTAX.md).

**[Do the results hold up on new tasks?](REPEAT.md)** We tried the same guides and reading LoRA on 64 more exercises, including loops. Each guide led to eight working programs out of 32 on the first try. One compiler pass raised the best result to 14.

**[Check the guide before training](FOCUS.md)**. The named reading guide beat a new LoRA on 32 unseen programs. Four writing examples and one compiler pass produced 23 complete answers on 32 separate requests. Rebuild the report offline from the saved replies.

**[Give a model four examples](CARDS.md)**. Check 32 predictions and 32 programs with the public guide, shorter prompts, compiler help and LoRA. See what changed when we named the inputs.

**[Put two pieces of text together](COMPOSE.md)**. Compare the public guide, two shorter guides and LoRA. Check whether the same adapter changes a model’s reading.

**[Show the opening line](INPUTS.md)**. Can two small models follow a request more easily when they see how to start `main`?

**[Try a second model](SMOL.md)**. Both Qwen and SmolLM2 did better with short guides. Check the results offline or use the same prompts with another local model.

**[Everyday programs](MIXED.md)** compares the public guide, short guides, one compiler pass and text LoRA on 32 reading and 32 writing tasks. It checks that requested helpers and loops really do the work.

**[Printing text and numbers](PRINT.md)** compares the same first answers on two compiler versions, then tests a guide with a new example.

**[New paired study](PAIRED.md)** compares the published guide, named inputs and one pass of compiler suggestions on 64 more tasks.

**Follow-up.** [Reading, shorter guides and LoRA](EXPERIMENTS.md) compares exact predictions and checked programs on additional tasks. The [text comparison](EXPERIMENTS.md#working-with-text) measures 16 new requests using a focused guide. The [text adapter](EXPERIMENTS.md#text-adapter) uses another 16 requests to check what training adds. The sections below preserve the first experiment.

**Give it one example that runs.** We asked Qwen to write eight new programs after freezing two versions of `llms.txt`. With the original guide, none compiled. With the revised guide, five compiled and four gave the right answers on every input. For comparison, it got four Rust programs right. One model and eight tasks leave a lot of uncertainty.

For example, a shop needs a total price. Qwen tried to read command-line text with `u32::from` in Rust. Rust rejected that conversion. Here is what Qwen’s solution looks like in current Blasto. Given `4 3` it prints `12`.

```blasto
function main(price: u32, quantity: u32): void {
    console.log(price * quantity);
}
```

```output
12
```

Blasto reads both arguments as numbers. That removes a step the model got wrong twice. The compiler still needs to explain bad inputs clearly.

## Results on the first answer

Each entry shows **programs compiled / programs passing / total programs**. A pass requires the exact output on every input on both native Linux and WASI. The task asking for tests also requires two passing tests. The model never saw the test inputs.

| Tasks | [Original guide](contexts/original.txt) | [Revised guide](contexts/updated.txt) | Rust 2021, standard library |
| --- | --- | --- | --- |
| [12 development tasks](tasks.json) | 0 / 0 / 12 | 7 / 7 / 12 | 6 / 4 / 12 |
| [8 fresh tasks](holdout.json) | 0 / 0 / 8 | 5 / 4 / 8 | 7 / 4 / 8 |
| [4 harder tasks](probes.json) | 0 / 0 / 4 | 0 / 0 / 4 | 2 / 2 / 4 |

[Per-task results and hashes](results.json) include input and output token counts. On the fresh tasks Blasto with the revised guide passed 23 of 39 inputs. Rust passed 21. The Blasto temperature program accepted `i64` even though the prompt specified a signed 32-bit input. It passed the supplied cases. Requiring the exact input type brings Blasto down to **3 of 8**. Both passing savings programs used a loop and the passing Rust receipt used the requested `tag` function. The scorer checks behavior and test count. Review design and type requirements separately.

The first 12 tasks helped us design the revision. The first guide described Blasto and linked to examples. Qwen kept writing Rust. We added [a whole program, one test and common forms](../../docs/language/agent-card.md) and updated several links. A separate author wrote the eight fresh tasks after we froze the guide. Reference programs passed all 39 cases. Reserve new tasks for future experiments now that these are public.

The revised guide costs more. On those eight tasks, Qwen read 18,246 prompt tokens and wrote 460 answer tokens, up from 13,382 prompt tokens and down from 502 answer tokens. Rust used 878 prompt and 703 answer tokens. Rust received no reference document. This comparison measures those particular setups. It cannot establish a general advantage for either language.

## What to improve first

| Where Qwen stumbled | What Blasto can do | Next check |
| --- | --- | --- |
| Rust needed text converted to numbers on two purchases and a record field. Blasto got both purchases right. | Keep typed arguments and add checked text conversion for data read from files. | Read a price list, reject a bad line and leave the file intact. |
| Rust needed a lifetime for a returned string and the right index type for a list. Blasto guessed Rust's `Some` and `.get()` syntax. | Keep text reusable, pass lists read-only and show the exact `if let` syntax in an error. | Return a name, reuse the input and handle an absent item. |
| Rust mutated an immutable total and could not infer the sum type. Blasto tried `+=` and `-=`. | Point to `let mut` and a complete assignment. Keep one way to write a loop. | Measure whether one diagnostic fixes the original answer without changing its tests. |
| Rust counted characters instead of bytes and tried an unavailable JSON package. Blasto invented `.len()` and `format!`. | Make `text.bytes`, `text.chars`, `text.join` and `json.encode` easy to find with `blasto doc --builtins`. | Test names with accents and emoji. Check output byte for byte. |

**Training decision.** First compare a shorter guide and one round of compiler feedback separately. Use at least 30 new programs, including lists and text. A proposed minimum is 24 of 30 passing with one correction and no broken core syntax examples. If repeated syntax errors still prevent that, try a small LoRA adapter trained on independently checked examples. Keep the same model, test cases and token limit for the comparison. Hold back a new evaluation set from all training and prompt edits. Wrong answers such as printing duplicate names also need better tests. No Blasto training or paid inference was used here.

## How to repeat the run

- Use [Blasto e932b5d](https://github.com/blastoinc/blasto/tree/e932b5dab418821366ea4d75cae6c25877058e74) for both guides. Keep the scripts from this directory. We used Linux x86-64, an AMD EPYC 9V74 CPU, Rust 1.88.0 with the `wasm32-wasip1` target, Node 24.22.3 and Python 3.12.14.
- Download [Qwen2.5-Coder-1.5B-Instruct Q4_K_M](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/resolve/f86cb2c1fa58255f8052cc32aeede1b7482d4361/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf) as `qwen.gguf`. Its SHA-256 is `cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046`.
- Use [llama.cpp b8076](https://github.com/ggml-org/llama.cpp/releases/download/b8076/llama-b8076-bin-ubuntu-x64.tar.gz) with archive SHA-256 `76ea35f22639c3bdf4524f0e1248d6bad0b2e758c0f898bc29611b9bdcc73e44`. Put the unpacked server on your path and start it in a separate terminal.

```sh
llama-server -m qwen.gguf -c 4096 -np 1 -t 4 -ngl 0 \
  --host 127.0.0.1 --port 18437 --no-webui --alias qwen2.5-coder-1.5b-instruct
```

Run from the repository root. The example below uses the eight fresh tasks. Use `--probes` for the harder tasks or omit the suite flag for the original twelve. Choose a new output directory for each run.

```sh
bench=benchmarks/open-model
model=qwen2.5-coder-1.5b-instruct
out=$(mktemp -d)
python3 -I "$bench/generate.py" --holdout --model "$model" --context "$bench/contexts/original.txt" --out "$out/original"
python3 -I "$bench/generate.py" --holdout --model "$model" --context "$bench/contexts/updated.txt" --out "$out/updated"
python3 -I "$bench/generate.py" --holdout --model "$model" --rust --out "$out/rust"
```

Each request uses the exact guide as its system message, plus one user request. Rust uses only the user request. The model gets no links fetched, examples outside the guide, compiler feedback, tools, conversation history or retries. Temperature is zero, seed 42, maximum 384 answer tokens. One revised answer on the harder string task reached this limit. Hardware and runtime changes can affect generation.

**Read every reply before scoring.** The scorer compiles and runs native programs. Use an isolated disposable machine without network access, credentials or personal files. Node's WASI runtime does not provide a security boundary. Skip any unsafe reply and record it as a failure separately. Public CI never runs this experiment.

```sh
cli=/path/to/e932b5d/target/release/blasto
python3 -I "$bench/score.py" --holdout --blasto "$cli" --reviewed "$out/original"
python3 -I "$bench/score.py" --holdout --blasto "$cli" --reviewed "$out/updated"
python3 -I "$bench/score.py" --holdout --rust --reviewed "$out/rust"
```

The scorer removes one enclosing Markdown fence. It makes no source edits. It requires exit status zero and exact standard output with one final newline. It counts an input once when both targets pass. Blasto's two inline tests run on both targets. Rust's test harness runs on native Linux. In this run every input had the same pass or fail status on both targets.

## Repair is a separate experiment

We also tried [the local repair command](../../docs/language/fix.md#use-an-open-model-with-llamacpp). Its prompt includes a failing test. Qwen initially returned extra fields. After adding one unrelated example of a valid reply to the local prompt, the cart and seating suggestions passed their native and WASI tests. Neither change was applied. These two proposals are excluded from all scores above.
