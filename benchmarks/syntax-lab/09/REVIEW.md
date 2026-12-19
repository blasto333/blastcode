# Session 09 · Choosing a value

[The pre-inference freeze](https://github.com/blasto333/blasto/commit/9b2ad1266ae9dbda836b0a81c95ea2155105026f) defines this exploratory paired comparison under the
[shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md).
Only choice expressions vary. The patch belongs in a disposable export of
`900e0cbce6f309ec62406faf692cfc38e03b9f2a`. It keeps statements and
checked bindings separate and lowers both choices to the same lazy Rust expression.

[protocol.json](protocol.json) fixes the 32 pairs per skill, the source and request
hashes, existing prompts, both branches, saved behavior, scoring and stopping rule.
Run `python3 -IB plan.py` here to verify the 192 requests without inference.
Repair reuses the 32 writing exercises and their 165 inputs. Five existing
calculations are inlined symmetrically to test nesting and grouping, with no
extra observations. No training rows, production changes or new guides.

The original compiler passed syntax v1. Both builds passed the offline
[parser controls](semantics.py) on Linux and WASI.

## First measurements

All 64 references passed both compilers on their own spelling and both
targets for 197 inputs per spelling per target. Each parser rejected all
64 opposite renderings. Both diagnosed the same holes in all 32 repairs.

Reading was correct on 19/32 with `if` and 16/32 with `?:`. The latter lost
race, pastries and rental with no gains (two-sided sign p = 0.25). Both
missed 26/32. Both read the nested scoreboard correctly. See [records](records.jsonl)
and [results](results.json) for the paired counts, costs and intervals.
Writing and repair are still running. The results here cover reading alone.
