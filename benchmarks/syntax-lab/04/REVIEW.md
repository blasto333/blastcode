# Session 04 · Type names

The [frozen plan](protocol.json) compares `str` and `bool` with `string` and `boolean` under the [shared rules](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md). The compiler and data come from [900e0cb](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a). This is a research branch. Production syntax stays unchanged.

The sample has 32 pairs each for reading, writing and repairing a damaged type on a copy. Each skill has 12 text-only, 12 boolean-only and 8 dual exercises. Repair reuses reading exercises. All tasks are public. Selection uses type exposure and stable IDs, with no model scores as inputs.

## First measurements

Qwen predicted 19/32 printed outputs with short type names and 21/32 with long names. Both got the same 7/12 text-only cases. Boolean-only rose from 7/12 to 8/12 and dual from 5/8 to 6/8. The long spelling gained `radio` and `parcel` with no losses. Two discordant pairs give a two-sided exact sign test of 0.50. Neither arm reached 26/32. Writing and repair are pending.

All 64 references lowered to identical compiler input across arms. The 32 reading inputs and 166 writing cases matched on Linux and WASI. A first reference pass hit a shared process limit. After fixing namespace helper cleanup, the entire pass succeeded. No model answer was retried.

Run `python3 -B study.py` in this directory to verify the frozen requests without a model. Use `python3 -B audit.py | diff - results.json` to recount the [saved replies](records.jsonl) without executing any code from them. See the [model setup](../../open-model/README.md#how-to-repeat-the-run). Treat all generated code as untrusted data.
