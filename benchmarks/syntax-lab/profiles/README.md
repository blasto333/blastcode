# Which complete function style helps a small model?

Six small models each tried the same eight problems in three languages. **Python led writing by one answer over Rust. Rust led reading.** Blasto came behind both on writing and repair. No style won across models and skills. Keep the current syntax while we test larger programs.

For example, a pool charges children under 12 three dollars. Everyone else pays six. Each model had to read a solution, write one from a description and fix one wrong operator. Each question started a fresh chat. The [tasks](tasks.json) show the three complete functions, broken versions and five test cases.

| Correct answers out of 48 per column | Read | Write | Repair | Writes passing all tests | Repairs passing all tests |
| --- | ---: | ---: | ---: | ---: | ---: |
| Blasto | 9 | 13 | 4 | 16 | 4 |
| Python | 8 | 20 | 7 | 27 | 8 |
| Rust | 11 | 19 | 7 | 25 | 8 |

Each cell below is **read / write / repair**, each out of eight. We used the instruction-tuned models in [models.json](models.json) without adapters.

| Family and size | Blasto | Python | Rust |
| --- | --- | --- | --- |
| Qwen2.5-Coder 0.5B | 1 / 1 / 0 | 0 / 3 / 0 | 1 / 3 / 0 |
| Qwen2.5-Coder 1.5B | 4 / 5 / 3 | 4 / 8 / 2 | 4 / 4 / 3 |
| SmolLM2 360M | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| SmolLM2 1.7B | 0 / 4 / 0 | 0 / 0 / 1 | 0 / 4 / 0 |
| Llama 3.2 1B | 1 / 0 / 0 | 2 / 4 / 0 | 1 / 2 / 0 |
| Llama 3.2 3B | 3 / 3 / 1 | 2 / 5 / 4 | 5 / 6 / 4 |

## What we learned

- On 14 of 48 Blasto writes the model changed the requested first line. SmolLM2 360M omitted `!pure` on all eight. Three Llama 1B replies put code on that line and another added a space. Test supplying a fixed header in the editor and requesting the body separately. Count the original result too.
- On 77 of 144 repair attempts the model sent the broken code straight back after removing allowed formatting. Test a short failing example next. This study used a description and damaged function. It did not run `blasto fix` or send test output.
- Python used typed `def`, indentation and `return`. Rust used typed `fn`, braces, `let` bindings and a final expression. Blasto used its current syntax, including `!pure`. The Rust and Blasto examples are particularly close on these problems. Different language names, training familiarity, type rules and runtimes all affect the comparison. These are complete helper functions in the real languages, not three interchangeable Blasto parsers.
- Eight problems reused across models give only eight distinct problems. All use small nonnegative integers. A one-answer gap is too small to change a language around. Repeat with fresh strings, lists, errors and multi-function programs. Keep training data separate. The earlier short-guide experiments used different tasks and prompts.

## How we scored

The [frozen design](https://github.com/blasto333/blasto/tree/fb4cd7953501af3c39e2fe6d8c4f5ed2efe21324/benchmarks/syntax-lab/profiles) pins the models, tasks and all 432 request hashes. We rotated the first language, used one attempt per cell, temperature 0, seed 42, 32 output tokens for reading and 192 for code. No tests or feedback went into prompts. Writing and repair received a matching example. One response hit the limit.

- Reading required the exact integer for the fourth input, without any other characters.
- Code allowed one final newline and one outer Markdown fence. Writing required one complete function with the exact first line and all five outputs correct. The two loop tasks required a loop. The two typed local tasks required an explicit type on the named variable. Inferred types can give the right output while missing that instruction.
- Repairs needed the original function back exactly, including spacing. The separate behavior columns count eligible replies that passed all five calls even if the model reformatted a repair or ignored a structural instruction.
- Agents inspected all 288 code replies as text before replay. The sandbox accepts a limited set of numeric operations. A header mismatch, incomplete answer or unsupported construct gets no execution credit. A preflight rejection can include valid code outside this subset. See [review decisions](review.json), [execution observations](runs.jsonl) and [all scores by model](results.json). The offline report checks their consistency. It cannot independently prove a review decision or recreate an observed process status.
- Each driver made five calls. A failed process earned zero case credits. Blasto required the same five expected lines on native Linux and WASI. On two `supply_gap` writes, Qwen 0.5B and Llama 3B, both targets printed the same initial zero and failed. Exit codes differed (101 and 1). Both count as failures. The [controls](controls.jsonl) passed all 24 correct functions and caught each of the 24 damaged versions.

## Check the evidence offline

From this directory, use Python 3.12 or newer. These checks run no model and never execute saved answers.

```sh
python3 -IB infer.py --verify
python3 -IB test_report.py
python3 -IB report.py > /tmp/blasto-profile-scores.json
cmp results.json /tmp/blasto-profile-scores.json
```

Each line of [records.jsonl](records.jsonl) is one original answer with the request digest, completion status and token counts. `infer.cells(alias)` reconstructs the exact request bytes. `results.json` lists which tasks were gained or lost versus Blasto. Token counts use each model's own tokenizer.

## Repeat locally

For inference we used llama.cpp b8076 on CPU with Q4_K_M weights. The Linux archive SHA-256 was `76ea35f22639c3bdf4524f0e1248d6bad0b2e758c0f898bc29611b9bdcc73e44`. Use the exact repository revision, filename and digest for each model. Check its license before downloading. Example for one model after checking its hash, in two terminals in this directory.

```sh
llama-server -m model.gguf -c 4096 -np 1 -t 4 -ngl 0 --host 127.0.0.1 --port 18437 --no-webui --alias qwen05
```

```sh
python3 -IB infer.py --model qwen05 --out /tmp/qwen05-new.jsonl
```

Use a new output file. Repeat in model manifest order, one server at a time. Llama 3B used loopback port 18439 in the initial collection. Its client paused between requests to reduce contention. Request bodies were unchanged. No external API keys or paid calls were used. New replies can differ even with a fixed seed.

**Keep replay off public CI.** Review every response before running code. Use a disposable Linux environment without credentials, private data or external network access. The worker uses Bubblewrap, prlimit, a read-only toolchain and a new temporary filesystem per answer. A sandbox reduces risk and still shares the host kernel. Use Rust 1.88.0 with `wasm32-wasip1`, Node 24.22.3, Python 3.13.5 for the worker and a release build of the Blasto compiler from this checkout. The compiler frontend was unchanged in the concurrent project-map work.

For reviewed data, from this directory set `BLASTO` to the absolute CLI path. Record the journal digest at review time. Supply that saved value in `REVIEWED_SHA256`. Keep the output separate from the existing evidence.

```sh
python3 -IB execute.py --blasto "$BLASTO" --references > /tmp/blasto-controls.jsonl
python3 -IB execute.py --blasto "$BLASTO" --reviewed records.jsonl --sha256 "$REVIEWED_SHA256" > /tmp/blasto-runs.jsonl
cmp controls.jsonl /tmp/blasto-controls.jsonl
cmp runs.jsonl /tmp/blasto-runs.jsonl
```
