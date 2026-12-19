# Can one small model use four languages on the same problems?

The [frozen plan](protocol.json) covers 32 reading questions, 32 writing requests and 32 repair attempts per language. These are existing public evaluation exercises. The first 16 per skill use text and decisions. The second 16 use loops and helpers. Both blocks are fixed in advance.

Use the [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) and [compiler snapshot](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a). No new syntax, training, guides, production files or deployment.

Run `python3 -B freeze.py` here to check the sources, prompt hashes, case hashes, selection and training exclusions without a model. The [materials](study.py) use the same example in each language and keep the CLI adapter outside the requested functions. [Reading](reading.json) and [writing](writing.json) contain hand translations for comparison. The Blasto originals and answer keys stay in the two fresh v2 suites.

The writing answers must use the required loops and helpers. Repair starts from a separate damaged copy of each writing reference. Only the line with the damaged output call may change. Compiler-only suggestions are measured separately. Results, execution checks and independent review are pending.

## First measurements

The [first 64 predictions](records.jsonl) cover 16 questions on words and decisions. Against the saved answers, unchanged Blasto scored 6/16. Python and TypeScript each scored 4/16 and Rust scored 2/16. Compared with Python, Blasto gained three and lost one. It also gained three and lost one against TypeScript, and gained four and lost none against Rust. These are preliminary text scores. Independent scoring agreed. Reference execution, the second block, writing and repair checks are in progress.

[Token counts](tokens.json) give typed function source and complete source in that order for each reference. We used the [pinned local runtime](../../open-model/README.md#how-to-repeat-the-run) with its published checksums. [infer.py](infer.py) sends the frozen prompts only to loopback on explicit invocation.
