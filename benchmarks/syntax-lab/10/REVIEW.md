# Should a loop use `range(start, stop)`?

**Defer the change.** Qwen wrote two more complete programs with `range`. It gave exactly the same nine predictions with both spellings and fixed the same one damaged loop. The [rule frozen before inference](protocol.json) requires gains in at least two skills to advance. Leave Blasto unchanged.

| One attempt per exercise | `start..stop` | `range(start, stop)` | Range gains / losses |
| --- | ---: | ---: | ---: |
| Exact printed output | 4/9 | 4/9 | 0 / 0 |
| Writing, built for both targets | 5/10 | 6/10 | 3 / 2 |
| Writing, complete without assistance | 3/10 | 5/10 | 3 / 1 |
| Repair, built for both targets | 6/10 | 4/10 | 1 / 3 |
| Repair, correct and confined to the stop | 1/10 | 1/10 | 0 / 0 |
| Repair, exact restoration | 1/10 | 1/10 | 0 / 0 |

A build requires the requested dialect and a successful build on both Linux and WASI. The model received no feedback or retries. We applied zero compiler corrections, so the writing result with at most one correction is the same first attempt. Of 51 saved inputs per arm, writing passed 19 versus 26 and repairs passed 6 versus 7. Every saved input had to pass for a task to count.

## Where the answers differed

- **Reading.** Both got `cabletags`, `mail`, `pantry` and `signups` right. Both added Photo 4 to photos 2 and 3, and invented three pages for the empty `3..3` in `proofread`. In `rainchart`, both called the third day Day 2 after skipping a dry day.
- **Writing.** Both passed `chant` and `stickers`. Range gained `checkpoints`, `squares` and `stamps`, and lost `payments`. In **all four** disagreements the losing answer used `..=`. Blasto supports that inclusive form. This study asked for an exclusive loop and rejected it in both arms. The difference measures adherence to the requested syntax. We cannot conclude that range improves arithmetic. There were four inclusive attempts with dots and one with range.
- **Repair.** Both restored `days` in the reading-log task (ID `reading`). We replaced the stop with `BROKEN` on a copy and supplied only the task and damaged header. The reply had to preserve the iterator, start and punctuation. Only the parsed stop could be spliced back. The body and external cases were inaccessible. We removed one optional complete code fence and one optional final newline. One dots reply and five range replies had unclosed fences. Both `stickers` replies included body code. Dots also missed a brace in `hatrow` and chained two ranges in `ferry`. We rejected these proposals before compilation. No repair was applied to the repository.

### How often did an answer look one iteration off?

We compared wrong outputs to [outputs from shifting only the reference stop by one](offsets.json). These are matches on specific inputs. They cannot establish why an answer failed.

| Skill | Dots | Range |
| --- | --- | --- |
| Reading | `photos` +1 | `photos` +1 |
| Writing | `reading` +1 on zero days | None |
| Repair | `stamps` +1 at 100 days, `squares` −1 at side 12, `folds` +1 at 8 folds | None |

The writing reply initialized the total to the first day's pages even for zero days. The three repair matches used fixed stops of 101, 12 and 9. Each coincided with a shifted answer on just one input. We compared 113 safe shifts on both targets and omitted nine with unchanged output. Four decrements could underflow and three increments could index past a list, so we skipped those seven. Rejected code has no observed output. Fewer runnable repairs can hide errors.

The original inputs cover empty ranges, nonzero starts and single iterations. In `checkpoints`, visiting 7 through 7 requires one iteration starting at 7. The range answer printed 7 once. The dots answer used the inclusive form. No original reading input was a singleton. We also verified the existing `photos` program with 2 to 3 (one photo) and 4 to 2 (none) on both targets, without adding any model questions.

## Limits and cost

The [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) uses the [same compiler and data](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a) as this branch's base. We screened 27 evaluation suites by source before scoring. Of 264 reading and 360 writing rows, 250 and 304 had no range, 5 and 6 used inclusive ranges, and 40 writing rows lacked source. All 19 eligible exercises passed duplicate checks against training. Repair reuses the ten writing exercises. The four related families are accumulation, numbered lines, indexed lists and repeated text.

The descriptive 95% Wilson intervals are broad. Reading spans 19–73% in each arm. Writing spans 11–60% for dots and 24–76% for range. Repair spans 2–40% for each. Related tasks weaken any independence assumption. These public exercises cannot establish superiority or the 26/32 target. We had no disjoint families left for confirmation and ran no repeat.

| Total prompt and answer tokens per success | Dots | Range |
| --- | ---: | ---: |
| Reading | 646.75 | 652.75 |
| Writing | 2,477.67 | 1,498.80 |
| Repair | 7,284 | 7,376 |

[Results](results.json) include separate token counts, gains and losses, and zero-based input indices for every shifted-output match. We used the [pinned local Qwen2.5-Coder-1.5B-Instruct Q4_K_M and llama.cpp b8076](../../open-model/README.md#how-to-repeat-the-run), CPU only, one slot, four threads, 4,096 context, seed 42 and temperature zero. Each request started a fresh conversation. We alternated the first spelling by pair. The budgets were 64, 384 and 96 answer tokens for reading, writing and repair. No adapter or training was used.

## Verify locally

Run from this directory. The following checks read data only. They reconstruct the frozen prompts, match every request and execution to its source, and reproduce the totals without calling a model or running its code.

```sh
python3 -I plan.py
python3 -I score.py
python3 -B -m unittest
```

[The translator](dialect.py) checks only a narrow set of loop headers. It keeps arithmetic, names and `len(name)` in order. It rejects ambiguous calls, inclusive loops and the other spelling. All 19 reference pairs reject the opposite parser and lower to identical source. We checked the originals and shifted copies with Rust 1.88.0, Node 24.22.3 and Python 3.12.14. After installing `wasm32-wasip1` and running `cargo build --release --locked` at the repository root, `python3 -I reference.py` here rechecks the trusted inputs and regenerates the shifted outputs.

For an independent replication, use the linked model setup and start the single loopback server as documented there. Run `python3 -I infer.py --weights /path/to/qwen.gguf --out fresh.jsonl` only as an explicit local experiment. [The prompt builder](plan.py) uses the existing reading and short-v3 contexts, with the test and inclusive sentence omitted. The collector writes to a new file. Keep replications separate from these first answers.

Treat [raw replies](records.jsonl) as untrusted. We [inspected them](inspection.json) before compiling any code. An independent reviewer checked signatures, loop use, safe edits and the paired counts against the [execution log](executions.jsonl). Main names, types and order had to match. No helper was required. Of 22 accepted copies, 21 built and one failed parsing. All executed outputs and statuses agreed across targets.

To reproduce **only the inspected run**, use Linux x86-64 with a local Docker socket, Node and the Rust setup above. Run `python3 -I isolate.py` to build and smoke-test the image from the pinned source and locally cached dependencies. After reviewing the saved answers and safety decisions yourself, run `python3 -I measure.py --reviewed --out replay.jsonl` and `cmp executions.jsonl replay.jsonl`. Each source goes to a new offline, unprivileged container with no repository mount or credentials, a read-only root, bounded temporary storage, resource limits and timeouts. Expected outputs stay outside. Never run replies on the host. No public CI job calls a model.

All work is confined to this session. The language, guides, website and packages are unchanged. Any future proposal would need independent confirmation on unseen families, compatibility planning and separate review.
