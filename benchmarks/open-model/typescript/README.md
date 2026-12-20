# How well can a small model write Blasto?

We asked six local models to read programs, build new ones and fix bugs. Giving a model the entire function to repair lets it see the context. We still accept only one changed expression and test it on Linux and WebAssembly.

These are **evaluation tasks**. Keep the questions, answers, programs and model replies out of training. The TypeScript compiler checks its answers with `strict` and `noEmit`. It never generates or runs JavaScript. Node runs only the trusted benchmark tools and the WASI driver.

## A new set of questions

Each model tried eight questions per skill per language, once each. The six models were Qwen2.5-Coder 0.5B and 1.5B, SmolLM2 360M and 1.7B, and Llama 3.2 1B and 3B. The [exact weights](../compact/models.json) and [protocol](protocol.json) were fixed before generation. The 24 questions had 58 test cases. Against the local training export, no new task text or program matched. Even the [approximate check](../training-v2/diversity.py) that ignores names and literal values found no duplicate shapes for the 24 reference programs. Pretraining exposure is unknown.

| Out of 48 attempts per skill | Blasto, first run | Blasto, same replies with both text changes | TypeScript |
| --- | ---: | ---: | ---: |
| Predicted the exact output | 11 | 11 | 11 |
| Writing passed static checks | 30 | 37 | 47 |
| Writing also matched the required signature | 30 | 37 | 46 |
| Writing built for Linux and WASI | 30 | 37 | — |
| Writing passed the signature and all output tests | 13 | 13 | — |
| Changed only the permitted expression and passed static checks | 17 | 17 | 15 |
| Repairs passed every frozen test and matched the signature | 11 | 11 | — |

A dash means unmeasured. The first result uses the new syntax before the compiler accepted string plus string. That study became a development set once we read the answers. Checked string concatenation allowed six more programs to compile. Adding `charAt` allowed one more. Those seven still failed tests. For example, one printed the dock name before the boat and lowercased the wrong word. Language familiarity helps with syntax. The tests still need to cover the intended behavior.

[First run](first.csv) · [Replay](holdout.csv) · [Frozen problems and expected outputs](holdout.py) · [Untrusted replies and timings](holdout.jsonl)

### How we scored

- **Reading** uses exact text with an optional final newline. No partial credit or explanations. All six models in each language predicted the template string correctly. All six missed the double negative and both the counted loop and the while loop. The language change alone did little for reasoning about successive steps.
- **Writing** asks for the complete function and shows the required signature. We remove one optional outer Markdown fence. A complete solution must check, match parameter names and types in order, build and pass all cases on both targets. We do not patch answers.
- **Repair** asks for the complete corrected function. We parse it with the TypeScript parser and extract a single expression for the existing `console.log` call. The rest of the starter is retained. A changed signature, added statements, arbitrary calls, unchanged answer or truncated reply cannot earn a pass. The [scope check](repair.mjs) is a benchmark constraint. The CLI repair command has its own rules.
- **TypeScript** uses 5.9.3, an in-memory host with ES2022 and DOM declarations, no imports and no compiler suppression directives. `number` takes the place of precise integers in the same safe examples. TypeScript may infer a missing result type, but the signature metric requires the explicit `void` from the prompt. A static pass cannot establish behavior.
- **Time and tokens** cover generation only. The 144 requests per language used 17,892 prompt and 3,845 answer tokens for Blasto, 17,288 and 3,216 for TypeScript. Median request times were 796 ms and 768 ms respectively. On this shared CPU, two Llama requests exceeded 90 seconds while other work ran. We would not use the small median difference to rank the languages. Tokenizers also differ by model.

The [matched prompts](holdout.py) change the language label and type names. Each call starts a fresh conversation with the same example, temperature zero, seed 42 and a 4,096-token context. Output limits are 64 tokens for reading, 256 for writing and 192 for repair. We alternate language order across models and problems. One request ran at a time with four CPU threads and llama.cpp b8076. There was no adapter, paid service or model call in CI.

## What did the tests miss?

In one task, a store puts nails into packs of eight. The model needed to print how many nails were left. One Llama 3B answer calculated the right remainder and then divided it into packs of **seven** again. It passed the original cases for 3, 8 and 20 nails. With seven nails, it reported zero leftovers. There should be seven.

We kept the original scores and [added 17 boundary cases](probes.py) after seeing replies. On the [extra checks](audit.csv), 10 of 48 Blasto repairs held up. This is a reason to test just below and just above a boundary before trusting a fix.

### Does one failing example help?

We originally rejected 22 of 48 Blasto repair answers because they just repeated the broken code. We tried adding one example with the wrong and desired output to the prompt. We used six of the eight tasks. For the rental and sound tasks, every input that exposed the bug was already a hidden test. We left those tasks out of both groups.

The [follow-up protocol](probe-protocol.json) used the same six models, prompts and token limits as its [control](control-protocol.json). Both used a single CPU thread to avoid contention after stopping an incomplete four-thread follow-up. We ran both conditions again from scratch and alternated which went first across models. We kept the original hidden cases and the extra boundary probes separate from the public examples. We verified that the broken and fixed programs produce the public outputs. These 36 pairs per language are exploratory, since the tasks and the earlier replies were already known.

| Out of 36 repair attempts | [Without an example](control.csv) | [With an example](example.csv) | Gained | Lost |
| --- | ---: | ---: | ---: | ---: |
| Blasto passed the signature and all tests on both targets | 8 | 10 | 3 | 1 |
| TypeScript passed static checks and matched the signature | 11 | 16 | 5 | 0 |

Showing that one degree calls for a coat helped both Llama sizes swap the two labels. Qwen 1.5B fixed a prefix check. Qwen 0.5B had answered the nails question correctly but switched to Python when shown an example.

Both Blasto groups had 13 answers that passed static checks and 18 that repeated the bug. The example used 19% more prompt tokens across the 36 Blasto requests. Median generation time rose from 3.69 to 4.46 seconds on a shared CPU. Keep examples optional and repeat this on fresh tasks before changing the default.

[Control replies](control.jsonl) · [Replies with an example](example.jsonl)

## Replay of PR #117

The [earlier experiment](https://github.com/blasto333/blasto/pull/117) measured different models and tasks. Its 96 questions were already known when this compiler was built. Six reference programs shared an approximate code shape with the converted training pool. None matched token for token. These models ran without Blasto training. Its repair prompts required a single replacement line. On the Blasto side, 73 of 192 repairs hit the token limit and only 20 replies fit the one-line rule. None passed checking. We kept the old protocol for this replay.

| Out of 192 attempts per skill | PR #117 expanded frontend | New Rust frontend | TypeScript |
| --- | ---: | ---: | ---: |
| Exact reading | 18 | 18 | 20 |
| Writing checked | 25 | 28 | 94 |
| Writing with correct input types | 20 | 21 | 34 |
| Writing with full signature | 19 | 19 | 31 |
| Working programs with full signature | 11 | 11 | — |
| Repairs checked with full signature | 0 | 0 | 10 |
| Repairs passing tests | 0 | 0 | — |

Three additional answers compiled. LFM2 350M's shift and zigzag and LFM2 700M's wave reused names from the guide, so none had the right signature. No working programs were lost. Qwen 1.5B's incorrect unsigned zigzag program failed on both platforms with different exit statuses. Both failures count against it. The TypeScript answers that passed repair checks could still remove the print statement. The numbers from these two studies do not isolate the effect of a changed prompt, model or language.

[Replayed measurements](pr117.csv) · [Fixture data](pr117.jsonl) · [Pinned original questions, prompts, models and scores](https://github.com/blasto333/blasto/tree/203c9df3f12365b463ad1925835cf2310002d1b6/experiments/typescript-blasto/study)

The replay reads the archived familiar-API and TypeScript replies as data from the pinned Git commit. It never loads the experimental compiler. The fixture file stores the 96 familiar-API reference programs, the matching cases and both arms' repair starters. Every model answered 32 questions of each kind. The three families were SmolLM2 135M and 360M, LFM2 350M and 700M, and Qwen2.5-Coder 0.5B and 1.5B. Both arms had the same budgets of 64, 384 and 64 tokens. These timing records include eight overlapping requests per batch. The TypeScript arm was collected separately.

## Reproduce locally

Use Python 3.12+, Node 22+, Linux x86-64, bubblewrap with user namespaces, a Rust toolchain with `wasm32-wasip1` and the source build of Blasto. The [compact runner](../compact/replay.py) mounts only its tools and drivers, creates a disposable namespace without network access and limits CPU, time and output. There is no unsandboxed fallback. Use a disposable machine. After building from the repository root, run these commands here.

```sh
npm ci --ignore-scripts --no-audit --no-fund
npm test
python3 -IB test_measure.py
python3 -IB measure.py static
python3 -IB measure.py references
out=$(mktemp -d)
python3 -IB measure.py inspect > "$out/review.jsonl"
```

Read **every** source, case and input in that file. Stop if any program is unsafe. Only after reviewing, use its SHA-256 as the argument below. The command repeats the static checks and verifies that exact source and case list before running any model answers.

```sh
python3 -IB measure.py score --reviewed-sha256 REVIEWED_DIGEST --details "$out/details.jsonl" > "$out/result.csv"
diff -u holdout.csv "$out/result.csv"
```

For the historical study, fetch the archived data with `git fetch origin refs/pull/117/head` and add `--pr117` to each `measure.py` command. Inspect again and use that review's own digest. Compare against `pr117.csv`. The earlier baseline in `first.csv` is a historical observation from development.

Add `--audit` to score the original repair answers against the supplementary probes. For the follow-up use `--audit --control` or `--audit --example`. Each requires a separate inspection and matching review digest. `references --audit` also checks both sides of the public examples.

To collect fresh replies, use separate files in a new directory. The [local model launcher](../compact/server.py) downloads public files, verifies checksums and uses a loopback server. Collection never runs model code. New replies and timings can vary. Use `--journal "$out/new.jsonl"` for the static check, inspection and scoring steps.

```sh
out=$(mktemp -d)
for model in qwen05 smol036 llama1 qwen15 smol17 llama3
do
    python3 -IB collect.py "$model" "$out/$model.jsonl" || exit 1
done
cat "$out"/*.jsonl > "$out/new.jsonl"
```

For the follow-up, collect the six models with either `--control` or `--example`, saving each group's journals in its own directory. Only these follow-up flags select one CPU thread. Score the new files with their matching flags.
