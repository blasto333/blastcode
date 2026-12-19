# Session 12 · Keep the current purity marker

Keep `fn cost(n: u32) -> u32 !pure`. Moving the marker to `pure fn cost(n: u32) -> u32` gained two correct predictions and lost three. Both spellings produced the same 18 complete programs. Both restored every missing marker on this narrow, explicitly prompted repair task.

| First answer, 32 pairs each | Suffix | Prefix | Prefix gains | Prefix losses |
| --- | ---: | ---: | ---: | ---: |
| Exact output prediction | 14 | 13 | 2 | 3 |
| Writing, built on both targets | 21 | 20 | 0 | 1 |
| Writing, all outputs correct | 19 | 18 | 0 | 1 |
| Writing, complete including helper and signature | 18 | 18 | 0 | 0 |
| Safe declaration repair, all outputs correct | 32 | 32 | 0 | 0 |
| Exact restoration on a protected copy | 32 | 32 | 0 | 0 |

The [decision rule](protocol.json) required at least 26/32 on reading and writing separately before a second local model could confirm a gain. Neither spelling cleared either bar. There were zero compiler edits and no writing retries. The repair trial was separate.

These are public exercises with related formulas. One model and one answer per condition leave substantial uncertainty. The marginal 95% Wilson intervals are 28–61% versus 26–58% on reading and 39–72% for both on complete writing. Both repair intervals are 89–100%. They describe individual proportions, with no adjustment for related tasks. A one-case difference does not establish superiority.

## What changed in a pair?

- **Reading.** Eleven predictions passed both ways and 16 failed both. The prefix gained `cards/nickname` (letter case) and `cards/concert` (boolean order). It lost `cards/relay` (line order), `focus/window` (20 instead of 14) and `fresh/doorbell` (one missing space). We compared the entire reply with the saved output, allowing one optional final newline.
- **Writing.** The suffix passed 96/160 saved inputs and the prefix 91/160. All five extra passes came from `focus/attic`. The suffix printed the right text directly, omitting the required `locator` helper. The prefix declared and called it but tried to add strings with `+`. Neither was complete. Both arms used the wrong formula on `mixed/seedpackets` (1/5 each) and omitted the `matched` input on `fresh/donations` (0/5 each). The other 11 joint failures did not build in either arm.
- **Purity and use.** The suffix declared 31 required helpers and the prefix 32. Among those present, both arms had zero missing or incorrect markings, zero unused helpers and zero attempted side effects. All 64 replies were inspected, including compiler failures. Both answers to `mixed/surnames` and `fresh/birdcall` used the helper twice but did not satisfy the complete contract. No task required a loop.
- **Body controls.** Every supplied body was identical between arms. Writing required independent generation from a request. Of 31 comparable generated helper bodies, 28 were byte-identical. They differed on `cards/headline`, `focus/elevator` and `fresh/crossword`. The remaining pair was missing `locator`. After marker translation 26 whole programs were identical. We kept all 32 pairs.
- **Repair.** We removed only the purity marker from the same first line. Qwen saw the broken line and a matched example from the existing hours helper. It got one attempt and saw no solution body, tests or outputs. The editor accepted only the original declaration tokens with the requested marker and allowed horizontal spacing. It copied the rest byte for byte. Every reply exactly matched its original marked header. This narrow task tests restoring an identified omission. It tells us little about finding a missing marker without a hint or repairing logic.

For the subset where all helper results were `u32`, the suffix and prefix scored 5/13 and 4/13 on reading, 11/15 each on writing and 15/15 each on repair. The wider analysis keeps other existing result types fixed within each pair to reach 32 per skill.

| Total prompt + completion tokens per success, failures included | Suffix | Prefix |
| --- | ---: | ---: |
| Reading | 310.21 | 331.31 |
| Complete writing | 828.39 | 825.00 |
| Safe repair | 108.19 | 105.19 |

## What was held fixed?

The [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) fixed the compiler and data at [900e0cb](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a). [The plan was pushed before inference](https://github.com/blasto333/blasto/commit/cfb9d4876d0680fab356f086aa115ef4a2939f61). We selected all eight `helpers` rows from each of mixed, cards, focus and fresh v2 per skill. Other groups and suites were outside this sample. We checked against 496 training rows for duplicate sources or requests. There were 64 distinct source exercises, 12 operation families per skill, 14 families overall. For example, `focus/tally` and `fresh/league` both score three points per win. Repair reused writing IDs. No post-selection exclusions.

For reading we marked all helpers, including those in 28 previously unmarked programs, and supplied the same named inputs. For writing we used the existing focus examples with only the marking instruction and example declaration changed. Each request used a fresh chat without history, answers, test cases or reference solutions. The [adapter](syntax.py) checks the spelling and moves only a declaration marker. Both parsers reject the opposite spelling on all 64 references and leave missing markers missing. The unchanged compiler enforces restrictions. Both arms rejected a helper printing or calling `main` on `cards/tiles` and a list parameter without a marker on `cards/podium`. Local mutation remains allowed.

Each reference pair yielded identical compiler input. We ran that input once on each target. All 192 reference inputs matched on Linux and WASI. The initial reference check hit a host process limit at `fresh/snowday`. We added process cleanup and accounted for other processes under the same user, then verified the full unchanged set. No inference was repeated. The 41 writing builds and 64 repaired copies produced identical results across targets on all 525 executed inputs, including wrong answers. Each repair arm passed all 160 inputs. The 23 rejected writing attempts remained failures in every denominator.

## Audit without a model

Run in this directory with Python 3.12. The commands verify the frozen inputs, check the adapter and scoring rules, and rebuild the counts in memory from [replies](records.jsonl), [reference executions](references.jsonl) and [candidate executions](runs.jsonl). The [results](results.json) include per-case decisions, paired IDs, counts, intervals and tokens. The straight-line call checker handles direct calls and simple aliases. Manual review checked actual use, including code the compiler rejected. A separate reviewer reproduced the reading counts and an independent scorer checked all writing answers and executions. No model or candidate runs in this audit.

```sh
python3 -B plan.py
python3 -B -m unittest
python3 -B score.py
```

## Reproduction details

Use an isolated local machine. The run used Linux x86-64, Intel Xeon Platinum 8573C, Python 3.12.14, Rust 1.88.0, Blasto 0.4.0 built at the snapshot, Node 24.22.3, GCC 14 and Bubblewrap 0.12.0. The [open-model setup](../../open-model/README.md#how-to-repeat-the-run) pins the verified untuned Qwen2.5-Coder-1.5B-Instruct Q4_K_M and llama.cpp b8076 (d61290111) downloads. Use the documented server flags plus `--offline --no-cache-prompt` on loopback only. The optional command `python3 -B infer.py --local-qwen NEW.jsonl` writes a new file. It submits only the two frozen messages and generation settings, with seed 42, temperature 0 and 64/384/96 token caps for reading, writing and repair respectively. Hardware can affect generation. No public CI inference.

To repeat execution, use the pinned compiler and exercise files with the session directory present. Install the Rust `wasm32-wasip1` target and build from the repository root with `cargo build --release --locked`. Inspect every reference and every reply first. Reject unsafe replies. From this directory, `python3 -B execute.py --references NEW-REFS.jsonl` checks the reviewed references. For the saved replies only, use `python3 -B execute.py --reviewed-sha256 DIGEST NEW-RUNS.jsonl` with the SHA-256 of the exact inspected `records.jsonl`. Compare against the saved logs. The digest binds the run to a file and does not replace inspection.

The runner needs Debian x86-64 system paths and user namespaces. Each process has its own Bubblewrap network, PID and mount namespaces with a cleared environment. No repository or credentials are mounted. Only compiler processes see the toolchain and a temporary work directory. Wall time limits are 30 seconds for compiler steps and 5 seconds for programs. CPU, memory, processes, files and output are bounded. No host fallback. Require successful checks, both builds, zero exit, empty program stderr and exact stdout including the final newline for every input on each target.

The README, goals, plan, language reference, examples, packaging and website still describe the existing spelling. No production changes, new guides, website changes, deployment or releases. A future spelling change would still need unseen exercises, compatibility planning and separate review.
