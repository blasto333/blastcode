# Statement endings · Session 07

**Plan frozen before inference.** Compare only mandatory statement endings on existing, single-line exercises. This is an experiment on copies. The compiler, guides, packaging and website stay unchanged.

[Shared protocol at 56f31de](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) · [Compiler and data](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a) · [Frozen comparisons](protocol.json)

Run `python3 -IB experiment.py verify` from this directory to reconstruct the prompts and verify selection, behavior fixtures, input hashes, identical lowered source and cross-rejection without contacting a model. Each model request contains only the two messages and fixed decoding settings assembled by `request`. The reading inputs are public. Writing receives just the specification. Repair receives that specification and a damaged copy with one statement replaced by a hole.

## First measurements

Each spelling got the same 8 of 32 predictions right. Only `tide` and `crossword` gave different raw predictions, both wrong in both arms. The 64 replies used 9,094 prompt and 178 completion tokens per arm. The reading result alone rules out the planned repeat. Writing, repair, isolated verification and independent review are still in progress.

Replay the [reading records](reading.jsonl) against the frozen tasks with `python3 -IB score.py --reading-only`. The first push fixed all requests. Subsequent parser hardening recognizes extra malformed separators in diagnostics, rejects non-ASCII numeric tokens and avoids reserving the internal names used for helpers and assignments. No reference, prompt or scoring rule changed.
