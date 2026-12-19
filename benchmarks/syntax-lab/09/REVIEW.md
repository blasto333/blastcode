# Session 09 · Choosing a value

This is the pre-inference freeze for an exploratory paired comparison under the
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
[parser controls](semantics.py) on Linux and WASI. Full reference checks,
measurements and independent review are pending.
