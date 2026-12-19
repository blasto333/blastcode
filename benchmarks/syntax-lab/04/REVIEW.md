# Session 04 · Type names

The [frozen plan](protocol.json) compares `str` and `bool` with `string` and `boolean` under the [shared rules](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md). The compiler and data come from [900e0cb](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a). This is a research branch. Production syntax stays unchanged.

The sample has 32 pairs each for reading, writing and repairing a damaged type on a copy. Each skill has 12 text-only, 12 boolean-only and 8 dual exercises. Repair reuses reading exercises. All tasks are public. Selection uses type exposure and stable IDs, with no model scores as inputs.

Run `python3 -B study.py` in this directory to verify the frozen requests without a model. The spelling tests run with `python3 -B -m unittest test_spellings`. Local inference, isolated execution, scoring and independent review are pending.
