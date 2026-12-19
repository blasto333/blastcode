# Session 12 · Where should purity be marked?

The frozen [protocol](protocol.json) compares the existing suffix with a prefix on 32 reading, 32 writing and 32 declaration repair pairs. The [shared rules](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) fix the compiler and exercises at 900e0cb. These are public exercises. The repair set reuses the writing IDs.

Run `python3 -B plan.py` here to verify the selection, prompts and hashes without a model. The selection excludes 496 training rows. The release compiler was built with Rust 1.88.0 and the locked dependencies. Paired inference, offline scoring and independent review are pending. All work stays in this folder. No public guide, compiler, website or package change is proposed.
