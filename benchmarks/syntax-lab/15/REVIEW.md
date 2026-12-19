# Syntax 15 · Keep the whole-function reply for this setup

**Whole-function replies safely repaired 19 of 21 helpers. Expression replies repaired none.** The final edit was limited to the same compiler-identified expression in both arms. The model often returned the whole function even when asked for an expression. This measures how well it follows the requested format as well as whether it can find a calculation.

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

The expression arm lost 19 pairs, gained none and tied on two failures. All 21 expression replies failed before execution. Eleven contained a function declaration, one contained a return statement inside a Rust fence, and nine were malformed. No code was extracted from a rejected reply. The 12 flags describe attempted insertions outside the expression grammar. No protected code or test changed. The compiler alone offered zero fixes.

Six successful functions reformatted a conditional inside the span. Two built but failed behavior. `focus:elevator` subtracted in the wrong direction on two inputs and overflowed. `mixed:seedpackets` doubled the row count instead of adding two spare seeds to the product and missed four inputs. Native Linux and WASI agreed on the outcomes.

The [pre-inference plan](protocol.json) uses the [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md). The first 21 pairs cover four families. Counting the related `tally` and `league` formula once gives 18/20 versus 0/20. The 95% Wilson intervals are 71.1–97.4% and 0–15.5%. The two-sided paired sign test gives p = 0.0000038. These describe related public examples on one model. The negative primary comparison stops the study before the 11 reserved text-input repairs.

An independent scorer reconstructed the prompts and checked candidate hashes, outputs and counts. The original 96 skill rows cover 88 distinct sources. All 352 saved reference inputs passed on both targets. Reading and writing controls are in progress. Use the [saved observations](data/) and [reproduction steps](REPRODUCE.md) for the audit. During this milestone, append `--primary-only` to the report command.
