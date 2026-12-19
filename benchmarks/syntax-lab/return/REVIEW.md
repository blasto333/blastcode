# Should a helper end with return?

**Keep the current spelling for now.** With Qwen, both versions got the same five predictions right. Each solved four programming tasks but only one of those successes was shared. A second model did not improve its writing with explicit returns either.

| Qwen2.5-Coder 1.5B | Final expression | Explicit `return expression;` |
| --- | ---: | ---: |
| Exact output prediction | 5/16 | 5/16 |
| Complete program | 4/16 | 4/16 |
| Exact repair, raw answer as requested | 0/16 | 0/16 |
| Exact repair after removing one outer code fence | 15/16 | 13/16 |
| Also allowing one optional final newline | 15/16 | 14/16 |

The last two rows are additional analysis after seeing the formatting failures. The model wrapped 31 of 32 repairs in Markdown. Three replies also removed `!pure`. Those edits fail even if the example still prints the right answer. No repair was applied.

## Same programs, second model

We gave [SmolLM2 1.7B](../../open-model/SMOL.md#repeat-with-a-local-model) the same 96 prompts in the same order. The [saved replies](smol-records.jsonl) cover the same exercises. The number of distinct tasks stays the same.

| SmolLM2 | Final expression | Explicit `return expression;` |
| --- | ---: | ---: |
| Exact output prediction | 1/16 | 2/16 |
| Built with requested input types | 1/16 | 0/16 |
| Writing inputs passed on both targets | 1/80 | 0/80 |
| Complete program | 0/16 | 0/16 |
| Exact repair, raw answer | 0/16 | 0/16 |
| After removing one outer code fence | 0/16 | 0/16 |
| Also allowing one optional final newline | 3/16 | 2/16 |

In the one build, the model subtracted temperatures in the wrong order and skipped the helper. One answer with the original spelling ran out of tokens. We counted it as a failure. All writing answers were inspected before scoring. The two compiler binaries were unchanged.

SmolLM2 tried to give `main` a result type in 19 of 32 writing replies. Qwen did this in 3 of 32. Blasto currently expects `main` to print and helpers to return values. Next isolate whether making that difference more obvious helps. Avoid changing the language based on a tie or one model's mistakes.

## What changed

The [experimental patch](return.patch) requires the word `return` at the final result of a helper and a semicolon after that expression. Early returns remain unavailable. The ordinary compiler keeps its existing rules. We built two separate binaries from [the same snapshot](https://github.com/blasto333/blasto/tree/6f5de05a8d5d25ccc06775b45faee0e61cfea826). Each accepted its own spelling and rejected the other on the same doubling example. The patch is research data. It never runs in a normal build.

We reused the helper exercises from [focus](../../open-model/FOCUS.md), [fresh reading](../../open-model/fresh-reading-v2/) and [fresh writing](../../open-model/fresh-writing-v2/). This pilot predates the 16 sessions. The two eight-task writing groups include similar scoring problems. Each task mentions returning a value in English. This is one small sample, with no new holdout or training.

- Reading used the same named inputs and question. Two programs had two helpers. Only their result spelling changed.
- Writing used the same requests, with the corresponding rule and one example changed in the [four existing examples](../../open-model/contexts/cards.txt). This compares two ways to end a helper. We changed the keyword and semicolon together. All 32 Qwen replies were inspected before scoring. We removed one optional outer Markdown fence. All eight builds passed all five cases each on native Linux and WASI. We inspected the requested pure helper signatures and calls. Three successes changed in each direction. The missing semicolon after an explicit result was a recurring failure.
- Repair removed one closing parenthesis from the first helper call in `main`. The model received the damaged source and a request to restore the delimiter without touching anything else. We compared text only. This measures a narrow copying and editing task. It does not show that a model can diagnose a crash.

The [96 saved Qwen replies](records.jsonl) include inputs, token counts and individual scores. Both Q4_K_M models used the [local setup](../../open-model/README.md#how-to-repeat-the-run) with llama.cpp b8076, CPU only, one slot, 4,096 context, four threads, seed 42, temperature zero and no adapter. Output limits were 64 tokens for reading and 384 otherwise. We sent only the user prompt and optional system text. Hidden expected results and scores stayed out of model requests. Treat all saved code as untrusted data.

## Check the evidence offline

From the repository root, use Python 3.10 or later. An empty diff means the totals match the [saved results](results.json).

```sh
d=benchmarks/syntax-lab/return
work=$(mktemp -d)
python3 -IB "$d/audit.py" > "$work/results.json"
diff -u "$d/results.json" "$work/results.json"
```

The [audit](audit.py) verifies the two saved archives, rebuilds the [prompts](prompts.py) from the original exercises and checks all 192 request hashes. Each `answer.sha256` covers the request body. The file hashes cover the replies. It scores reading and repair again and checks the saved writing results against the recorded helper reviews. It never calls a model or runs generated code. A fresh execution would still be needed to verify the recorded builds and test runs.

- In the summary, `passed`, `gained` and `lost` use the strict score. For repair this means a byte-for-byte match. In the raw files the older `passed` field allows a code fence and one optional final newline. The summary calls that measure `optional_newline`.
- `tokens_per_success` divides all input and output tokens by the number of strict successes. It is `null` when no answer passed. Compare token costs within each model, since they count tokens differently.
- `main_with_arrow` counts writing replies containing a result arrow after the parameters of `fn main`. It is a clue about mistakes, separate from the score.

To inspect exactly what the models received, export the request bodies. Each file contains 96 lines, without scores or expected answers.

```sh
python3 -IB "$d/audit.py" --requests qwen2.5-coder-1.5b-instruct > "$work/qwen.jsonl"
python3 -IB "$d/audit.py" --requests smollm2-1.7b-instruct > "$work/smol.jsonl"
```
