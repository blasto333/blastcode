# Can a model write more working programs if we fix the first line of each function?

**Yes, in two small trials.** On 16 new tasks Qwen finished five programs correctly, up from three. SmolLM2 finished one, up from zero. Both still missed every task that took text as input. Keep this optional and experimental.

For example, the club treasurer needs to add dues to the starting balance and subtract fees. Qwen got the math right both times. On its own it wrote `!pure` before `fn`. The compiler rejected that spelling. When the local model server required the right header, the same math worked.

| New tasks, 16 per row | Built on both | Correct inputs out of 80 | All five outputs right | Complete | Group A / B complete |
| --- | ---: | ---: | ---: | ---: | ---: |
| Qwen free | 5 | 23 | 4 | 3 | 1 / 2 |
| Qwen fixed headers | 8 | 36 | 6 | 5 | 2 / 3 |
| SmolLM2 free | 1 | 0 | 0 | 0 | 0 / 0 |
| SmolLM2 fixed headers | 4 | 9 | 1 | 1 | 0 / 1 |

Qwen gained the club balance, pet boarding and hike checks. It lost the clock task. Both clock programs printed the right hour, but the second did the work directly in `main` and ignored `clock_hour`. SmolLM2 gained only the hike check. Its clock reply with fixed headers hit the token limit. Keep it in the denominator. [See the new results](confirm/results.json) and [call review](confirm/review.json).

Each of [group A](confirm/a.json) and [group B](confirm/b.json) has four text tasks and four other tasks from a separate author. We froze the [new requests](confirm/protocol.json) in [fdafea6](https://github.com/blasto333/blasto/commit/fdafea6ee06f4771ef9cbeb0d775b1216dbc80d6) after the pilot and before asking either model. No exact task or source repeats appeared in the nine training and thirteen earlier writing files we checked. Similar ideas can recur. Five examples cannot prove correctness. For instance, the free track-title answer wrongly strips spaces at the ends. No test there has outside spaces. It also omits the helper so it already fails.

## What we changed

Both local models saw the same [four examples](../../open-model/contexts/cards.txt) and the same task in each pair. The first two sentences already gave the function names, inputs and types. The [generator](experiment.py) reads only those sentences to create a rule for the model server. It never reads the reference solution or test cases to make that rule.

The rule limits which tokens the model can write. It fixes both function declarations, allows either order and asks for two balanced blocks without surrounding Markdown, extra functions or separate tests. The model writes the calculations, calls and output. These changes travel together, so the study cannot isolate one spelling or show that a different language syntax would help. The generator only understands these two task formats.

One independent answer per task and condition. Temperature zero, seed 42, 384 answer tokens, no LoRA, retry, tool use or compiler edits. This measures assisted writing. It does not measure reading, `blasto fix` or a new compiler feature.

## Earlier pilot on known tasks

| Reused tasks, 16 per row | Built on both | Correct inputs out of 80 | All five outputs right | Complete | Focus / fresh v2 complete |
| --- | ---: | ---: | ---: | ---: | ---: |
| Qwen free | 4 | 20 | 4 | 4 | 2 / 2 |
| Qwen fixed headers | 7 | 35 | 7 | 7 | 4 / 3 |
| SmolLM2 free | 1 | 1 | 0 | 0 | 0 / 0 |
| SmolLM2 fixed headers | 8 | 34 | 6 | 4 | 2 / 2 |

We reused the free writing answers from [the return study](https://github.com/blasto333/blasto/pull/95), then locked the [pilot requests](protocol.json) in [79deeeb](https://github.com/blasto333/blasto/commit/79deeeb6f14b4b3cc2cd0a85988b1ae55d279c17) before collecting fixed-header replies. Qwen gained fence, hiking and woodshop. SmolLM2 gained fence, tally, league and woodshop. Tally and league use the same scoring rule, so those four gains cover three distinct problems. Neither model lost a complete program. Both SmolLM2 attic replies hit the limit. Its fixed daychange and donations replies passed the examples but skipped the helper. [Pilot results](results.json) and [call review](review.json) are separate from the new round.

## What counts

We inspected each answer, removed at most one outer Markdown fence and ran the reviewed programs in disposable Linux namespaces. Each input needs exit code zero and exact output including the final newline on native Linux and WebAssembly (WASI). Build failures score zero. A complete program must also finish within the limit, match the required declarations, call the helper with the requested inputs in order, print its result and pass any included tests. No built reply included extra tests. The `helper` field counts an exact compiled helper signature. The `prints_call` field comes from reviewing the source for each successful build.

All 32 reference programs passed all 160 inputs on both targets. The targets agreed on every build and output in the 128 replies. A second run reproduced both execution logs byte for byte.

| Round | Model | Prompt tokens each way | Answer tokens free → fixed | Total tokens per complete program free → fixed |
| --- | --- | ---: | ---: | ---: |
| New | Qwen | 7,431 | 902 → 1,042 | 2,777.67 → 1,694.60 |
| New | SmolLM2 | 8,516 | 1,182 → 1,639 | undefined → 10,155 |
| Pilot | Qwen | 7,309 | 868 → 1,007 | 2,044.25 → 1,188 |
| Pilot | SmolLM2 | 8,361 | 1,256 → 1,370 | undefined → 2,432.75 |

Counts include failures. The grammar goes to the server separately from the prompt. Token totals omit its processing cost. Both models gained complete programs overall with no target differences, meeting the preselected rule for another experiment. One new success for SmolLM2 is weak evidence. Next compare requiring an actual helper call with fixing the declarations alone on new tasks, especially text. Keep the compiler and guides unchanged.

## Recheck offline

Run from the repository root with Python 3.12. These commands check the request hashes, pairing, recorded outcomes, manual decisions and saved totals. They cannot authenticate the model or independently verify the saved executions.

```sh
d=benchmarks/syntax-lab/headers
python3 -IB "$d/test_report.py"
python3 -IB "$d/report.py" | diff - "$d/results.json"
python3 -IB "$d/report.py" --confirm | diff - "$d/confirm/results.json"
```

## Repeat the measurements

For new inference use the pinned local [Qwen2.5-Coder 1.5B server](../../open-model/README.md#how-to-repeat-the-run) and [SmolLM2 1.7B server](../../open-model/SMOL.md#repeat-with-a-local-model) one at a time. Match the model and server hashes in the protocol. Use llama.cpp b8076, CPU only, four threads, one slot, 4,096 context tokens, Q4_K_M and port 18437. Keep new results separate. Hardware or server changes may affect the answers.

```sh
set -eu
d=benchmarks/syntax-lab/headers
out=$(mktemp -d)
# With Qwen running
for arm in free headers; do
    python3 -IB "$d/experiment.py" --confirm --model qwen --arm "$arm" --collect "$out/qwen-$arm.jsonl"
done
# Stop Qwen and start SmolLM2 before continuing
for arm in headers free; do
    python3 -IB "$d/experiment.py" --confirm --model smol --arm "$arm" --collect "$out/smol-$arm.jsonl"
done
python3 -IB "$d/collect.py" --confirm "$out" > "$out/records.jsonl"
```

For the pilot omit `--confirm` and collect only `headers` for each model in a new directory. In a checkout containing [the original control commit](https://github.com/blasto333/blasto/commit/272137371f8747c57302862dd5c41de11fd05b03), restore both archives before joining them. The collector verifies the archive hashes and selects the original writing answers marked `tail`.

```sh
for file in records.jsonl smol-records.jsonl; do
    git show "272137371f8747c57302862dd5c41de11fd05b03:benchmarks/syntax-lab/return/$file" > "$out/$file"
done
python3 -IB "$d/collect.py" "$out" > "$out/pilot.jsonl"
```

**Read every answer before running it.** For the saved replies only, work on an isolated disposable Linux x86-64 host without secrets or network access. Use bubblewrap with user namespaces, prlimit, a system C linker, Python 3.12, Node 24, Rust 1.88 and the `wasm32-wasip1` target. The worker limits time and scratch files. Use a host memory limit too. WASI alone cannot isolate an untrusted program. Never run model replies in public CI.

Set `cli` to the original compiler or a verified local build from [6f5de05](https://github.com/blasto333/blasto/tree/6f5de05a8d5d25ccc06775b45faee0e61cfea826). For a different binary digest add `--rebuilt` only after checking that build. Each replay checks the saved answers against the reviewed digest. For the pilot omit `--confirm` and use `$d` instead of `$d/confirm` for both files.

```sh
python3 -IB "$d/sandbox.py" --blasto "$cli" --confirm --references
python3 -IB "$d/sandbox.py" --blasto "$cli" --confirm --reviewed "$d/confirm/records.jsonl" > "$out/replay.jsonl"
cmp "$d/confirm/runs.jsonl" "$out/replay.jsonl"
```
