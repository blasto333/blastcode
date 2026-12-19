# Syntax 15 · Keep the whole-function reply for this setup

**Whole-function replies safely repaired 19 of 21 helpers. Expression replies repaired none.** In both arms only the same compiler-identified expression could change. The model often returned the whole function even when asked for an expression. The shared example from the existing [cards](../../open-model/contexts/cards.txt) shows a complete helper. It may encourage this response. The comparison measures compliance with these prompts as well as the calculation.

| First repair answer | Whole function | Expression |
| --- | ---: | ---: |
| In scope and built on both targets | 21/21 | 0/21 |
| Correct on all five saved inputs | 19/21 | 0/21 |
| Byte-identical restoration | 13/21 | 0/21 |
| Inputs passed across both targets | 99/105 | 0/105 |
| Attempts flagged as collateral | 0 | 12 |
| Accepted changes outside the expression | 0 | 0 |
| Prompt + completion tokens | 7,867 + 718 | 7,867 + 529 |
| Total tokens per safe fix | 451.84 | Undefined |

The expression arm saved 189 answer tokens, or 2.2% of total tokens. It lost 19 pairs, gained none and tied on two failures. All 21 expression replies failed before execution. Eleven contained a function declaration, one contained a return statement inside a Rust fence, and nine were malformed. No code was extracted from a rejected reply. These 12 flags count proposed insertions outside the expression grammar. In particular, a repeated wrapper counts as an extra declaration even if it matches the original. None of the rejected programs ran. No protected code or test changed. The compiler alone offered zero fixes.

Six successful functions reformatted a conditional inside the span. Two built but failed behavior. `focus:elevator` subtracted in the wrong direction on two inputs and overflowed. `mixed:seedpackets` doubled the row count instead of adding two spare seeds to the product and missed four inputs. Native Linux and WASI agreed on the outcomes.

The [pre-inference plan](protocol.json) uses the [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md). The first 21 pairs cover four families. For the 21 pairs the 95% Wilson intervals are 71.1–97.4% and 0–15.5%. The two-sided paired sign test gives p = 0.0000038. Counting the related `tally` and `league` formula once gives 18/20 versus 0/20. These describe related public examples on one model. The negative primary comparison stops the study before the 11 reserved text-input repairs.

## Reading and writing controls

Only the repair answer format changed, so we used the same reading and writing prompts in both arms. All 64 independent control pairs returned identical answers and token counts. Each skill had zero paired gains or losses. Both fell short of the project target of 26/32.

| Per arm | Built on both | Correct output | Complete | Tokens per success |
| --- | ---: | ---: | ---: | ---: |
| Reading prediction | — | 10/32 | 10/32 | 928.20 |
| First writing answer | 17/32 | 8/32 | 7/32 | 2,250.71 |
| Writing after at most one compiler pass | 20/32 | 11/32 | 9/32 | 1,750.56 |

Reading used 9,007 prompt and 275 answer tokens per arm. We accepted only the saved printed text with one optional final newline. One `stencil` prediction per arm reached the token cap and counted as a failure. For example, `wordpair` printed two parts in the reverse order from the prediction. The 95% Wilson interval for reading is 18.0–48.6%.

Writing used 14,166 prompt and 1,589 answer tokens per arm. Compiler corrections used no additional model tokens. Both targets passed 45/160 inputs on the first answer and 60/160 after compiler edits. Three copies per arm received a suggestion. `groceries` and `watercan` became complete. `hillwalk` then printed all five correct outputs but used the wrong parameter names, as did the first answer to `doubles`. We checked requested signatures, [helper calls and loop work](data/requirements.json) separately. Complete-program intervals are 11.0–38.8% before and 15.6–45.4% after compiler help.

## What was measured

We used the untuned Qwen2.5-Coder-1.5B-Instruct Q4_K_M on a local CPU. Each pair used two independent chats, one attempt per format, seed 42 and temperature zero. The frozen [request hashes and criteria](protocol.json) were pushed in [7d6662f](https://github.com/blasto333/blasto/commit/7d6662f795750e2743482fcbefc8b0a375971a58) before inference.

Each existing helper had one final expression. We removed it on a temporary copy and checked that the stock compiler reported an unresolved expression hole at the exact marker. Both prompts included the same task description, broken program and core diagnostic. Only the last instruction changed. The model received no reference answer, saved test, compiler suggestion or previous reply. The same byte range applied after decoding either answer format. A fix had to preserve every surrounding byte, parse as exactly one expression and pass every saved input on both targets. The test concerns missing results in short pure helpers. It does not cover arbitrary bugs, long functions or production repair.

The original 96 skill rows cover 88 distinct sources. All 352 saved reference inputs counted by skill passed on both targets. Eight helper tasks occur in both the writing set and the planned repairs, four of them in the measured primary set. Scores stay separate. We excluded training rows and checked for exact trimmed source or prompt overlap against 496 training examples. Related formulas still occur across public materials.

## Verification

An independent scorer reconstructed the prompts and checked candidate hashes, outputs and counts for all three skills. Review also caught a writing filter that missed same-line test declarations. We corrected it and added a regression test before executing writing candidates. The collateral counts now name the affected arm explicitly. All 14 session tests and 25 existing compiler edit tests passed.

See the [results](results.json), [observations](data/) and [reproduction steps](REPRODUCE.md). Generated code was inspected first. Only eligible programs ran in offline, disposable containers with limits, no credentials and no repository mounts. The compiler, checks, examples, guides, packaging and website need no changes for this experiment. No live repair, PR workflow, deployment or release was run by the benchmark.
