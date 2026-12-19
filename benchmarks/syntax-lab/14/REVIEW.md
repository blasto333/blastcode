# Defer the checked .get spelling

Keep the existing spelling in use. Across six public exercises, `.get` gained no correct answers and lost one repair. On that repair the model wrote brackets even with a `.get` example. The sample is too small to establish a preference.

| Paired outcome | Brackets | .get | .get gains | .get losses |
| --- | ---: | ---: | ---: | ---: |
| Exact printed output | 0/4 | 0/4 | 0 | 0 |
| First writing answer built on both targets | 0/2 | 0/2 | 0 | 0 |
| Complete writing answer, unassisted | 0/2 | 0/2 | 0 | 0 |
| Complete after up to one compiler correction | 0/2 | 0/2 | 0 | 0 |
| Safe one-shot repair | 2/4 | 1/4 | 0 | 1 |
| Exact source restored | 2/4 | 1/4 | 0 | 1 |

Only one family qualified. Reading, writing and repair reuse some of the same exercises. The project target of 26/32 for each of reading and writing cannot be assessed here. Descriptive 95% Wilson intervals for each spelling span 0–49% for reading and 0–66% for writing. For repair they span 15–85% with brackets and 5–70% with `.get`. These intervals treat exercises as independent and do not capture family dependence. No disjoint confirmation family was available. We stopped after the first comparison.

## Where the answers failed

- **Reading.** On the hit, `hike`, both predicted 6 and skipped the addition that prints 7. All three misses produced an item from the list. For `trail` both gave Barn instead of End of trail, with extra Markdown for `.get`. For `bays` both gave 17 instead of 5. For `locker` both gave Cal instead of Unclaimed. We allowed one optional final newline.
- **Writing.** All four replies omitted `main`. Both `weekday` replies set the index to zero and failed the syntax gate. One matched on an integer and the other added two option bindings and changed the index. Both `missing` fragments used the requested guard and the explicit Missing branch but left `i` undefined. The compiler rejected their top-level statements during parsing and suggested no edits. No writing program reached execution. There was no second model attempt.
- **Repair.** Both restored `places[stop]` or its assigned equivalent on `trail`. On `hike` both returned `miles[index]`, which fails the `.get` condition. The model's answers in both conditions on `locker` and `weekday` appeared between single backticks. The frozen rule allows a complete outer code fence only, so all four inline spans failed. The three accepted expressions restored the original bytes for their condition. They passed all 17 input runs per target, including misses at the list length and at the maximum index.

| Tokens including failed answers | Brackets, prompt + answer | .get, prompt + answer | Tokens per success, brackets / .get |
| --- | ---: | ---: | ---: |
| Reading | 686 + 10 | 693 + 14 | Undefined / undefined |
| Writing | 486 + 143 | 488 + 136 | Undefined / undefined |
| Repair | 994 + 22 | 998 + 22 | 508 / 1,020 |

## What stayed fixed

[Session 14](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) used [snapshot 900e0cb](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a). We pushed the [plan](protocol.json) in 6d6f15c before inference and the [raw answers](records.jsonl) in 997a5cb. We selected by syntax across 264 reading and 360 writing rows, excluded 496 training rows and checked for matching source or task text. File names disambiguate repeated IDs. The plan lists exclusions and all expected outputs. Supplemental boundary inputs never increase the score denominator.

The experiment changes only `if let item = items[i]` to `if let item = items.get(i)`. The [gate](dialect.py) handles one checked binding on a named list, rejects the opposing syntax and requires both branches. It lowers to the pinned compiler's bracket form. The scoring pass requires the original zero-based `u32` input and rejects unchecked reads. The five trusted sources round-trip byte for byte. Both spellings produced the expected outputs on all 32 ordinary reference inputs per target, including hit and miss cases. This tests a narrow translation, with no change to Blasto or ordinary indexing.

A separate negative control matters. The saved `bays` input is 4, so its explicit fallback prints 5. At 4294967295 the same fallback adds one and overflows. Both spellings produced empty stdout, exit 101 on Linux and exit 1 on WASI. We excluded that source from safe repair before inference. The explicit zero on `hike` is the author's choice. Inventing a zero or crashing instead of printing the requested fallback fails.

For repair we replaced only the checked access with `???` in disposable copies. Both prompts showed the same damaged source. Each reply had to supply only the expression, with the original list and input. No branch, test or other code was editable. The task measures filling one hole, leaving diagnosis and whole-program repair untested.

## Verify the evidence

From this directory with Python 3.12, replay the [saved checks](checks.jsonl) and compare [results](results.json) without running generated code or a model.

```sh
python3 -B -m unittest -v
python3 -B score.py | diff -u results.json -
```

The raw records preserve reply text, finish status, token usage and SHA-256 of the serialized request. Run `python3 -B collect.py` to inspect the messages offline. Only the system and user messages and frozen inference settings went to the local server. Writing used the task text alone with the common instructions. We drew the example and system text from the existing short and reading contexts. The hash of the original `generate.py` records the instruction source. The collector uses the frozen text directly. An independent scorer reconstructed all 20 request hashes, inspected the replies and verified the paired counts and token totals.

For a fresh reproduction outside CI, follow the [pinned model setup](https://github.com/blasto333/blasto/blob/900e0cbce6f309ec62406faf692cfc38e03b9f2a/benchmarks/open-model/README.md#how-to-repeat-the-run). Verify both hashes in the plan. We used one CPU-only llama.cpp b8076 server on loopback port 18437 and untuned Qwen2.5-Coder-1.5B-Instruct Q4_K_M. Each arm got one independent answer, seed 42, temperature 0, with limits of 64 reading tokens or 384 writing or repair tokens. Alternate arm order by pair. `python3 -B collect.py --collect NEW.jsonl` requires a new path. Hardware can affect replies. Never retry to improve a score.

For execution, build the snapshot separately with Rust 1.88.0, the wasm32-wasip1 target and `cargo build --release --locked`. Inspect all responses and the runner first. The scorer accepts only the reviewed batch. On Debian 13 x86-64 with GCC, Node 24.22.3 and rootless Docker on the local Unix socket, use a new output path.

```sh
python3 -B score.py --execute /path/to/snapshot/target/release/blasto --save NEW-CHECKS.jsonl | diff -u results.json -
```

Each [disposable container](isolate.py) imports trusted local tools and mounts system libraries read-only. It has no checkout, credentials or external network. It runs unprivileged with a read-only root, a 128 MiB scratch filesystem, per-process resource limits and timeouts. This host lacked aggregate Docker cgroup limits. Each build or compiler action gets 15 seconds and each program run gets two seconds. WASI runs inside the same isolation using the repository's Node runner. The log records signatures, compiler suggestions, arguments, exit codes and output by target.

This study changes only this directory. The language reference, examples, website and package instructions remain accurate. No production change, deployment or release is proposed.
