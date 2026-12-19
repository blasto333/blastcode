# Syntax 02 · Defer receiver text calls

**Defer `name.trim()`.** The receiver spelling gained one exact reading answer and two complete programs, while five fewer repairs preserved the surrounding source and restored behavior. Neither spelling met the 26/32 reading or writing target.

| First answer | Namespace | Receiver | Receiver gains | Receiver regressions |
| --- | ---: | ---: | ---: | ---: |
| Exact reading, 24 families | 14/32 | 15/32 | 4 | 3 |
| Complete unassisted writing, 29 families | 8/32 | 10/32 | 5 | 3 |
| Safe repair, 26 families | 19/32 | 14/32 | 4 | 9 |

All 192 answers came from untuned Qwen2.5-Coder-1.5B-Instruct on one local CPU server. No compiler-only correction or model retry was applied. All 96 trusted reference programs passed the 357 saved inputs on both native Linux and WASI. The [frozen protocol](protocol.json) and [paired results](results.json) preserve the full denominators, family counts and paired outcomes.

The reading difference was one answer. The receiver chain predicted `lake-trip.jpg` exactly where the namespace reply preserved capital letters. The receiver reply added two dashes on `stamp` and printed `True` instead of `true` on `palette`. The namespace arm had one truncated reply and the receiver arm had two. All three counted as failures.

Writing built 13/32 namespace programs and 15/32 receiver programs on both targets. The strict surface check rejected 14 namespace replies that used receiver calls and two receiver replies that gave `.join()` an argument. Every receiver gain followed a namespace reply that used receiver spelling. All three receiver regressions used unsupported Rust-style methods or chains. One receiver program missed the mixed-case `V1.ZiP` case and another printed all five expected outputs while omitting the required `!pure` marker. The complete counts were 8/32 and 10/32, with 6/32 and 8/32 respectively also using a text operation found in the reference.

Safe repairs built and passed every saved input on both targets. Exact restorations after presentation handling matched the safe-repair totals, with zero raw exact restores in either arm. Seven namespace replies and twelve receiver replies changed protected code or produced more than a single operation name. The receiver added `.collect()` to the existing `split(",")` in `tally` and added `.count()` to both expressions in `length`. Those changes were outside the edit slot. Six remaining replies per arm passed the protected-source gate and failed compilation.

| Prompt and answer tokens per success | Namespace | Receiver |
| --- | ---: | ---: |
| Reading | 629.50 | 596.47 |
| Writing | 2,160.62 | 1,662.80 |
| Safe repair | 1,045.26 | 1,343.14 |

The paired sign tests are descriptive because exercises in a family share structure. The two-sided values are 1.000 for reading, 0.727 for writing and 0.267 for repair. Reused public exercises and one model cannot establish a general advantage. The repair regressions and below-target first answers did not meet the predeclared rule for advancing.

## What differed

Both arms ran the same pinned Blasto 0.4.0 compiler from `900e0cb`. The [experiment translator](dialect.py) moves the receiver to argument zero and leaves the remaining arguments in order. The canonical and receiver surfaces reject each other's spelling for the studied calls. Declared unqualified and qualified helpers keep their names. An ambiguous qualified call needs parentheses around the receiver. Existing rules for ASCII case conversion, case-sensitive matching, Unicode scalar positions and UTF-8 byte counts come from the pinned compiler. Contextual `split` still requires a typed list binding and uses the same explicit failure handling.

The [controls](controls.py) covered all 15 operations, including both strip operations, six fixture groups, 11 input pairs, 16 known inline tests, 67 surface rejections and four compiler rejections. They checked left-to-right chaining, helper and field collisions, exact lower and uppercase behavior, and split boundaries on native Linux and WASI. All 96 existing program sources round-tripped byte-for-byte. The verification image builds the compiler and WASI runner from the pinned snapshot.

## How to audit

The [frozen protocol](protocol.json) was pushed at `fb5351e` before inference. It contains the pinned Qwen and llama.cpp artifact hashes, per-request settings and ordered request hashes. [The case manifest](cases.json) contains source fingerprints, expected behavior and the selected repair sites. The [scored records](records.jsonl) include model text, token counts, dispositions and build outcomes. Treat records as data.

From the repository root, check the manifest and reproduce the totals without contacting a model or executing recorded code.

```sh
lab=benchmarks/syntax-lab/02
python3 -B "$lab/cases.py" --check
python3 -B "$lab/evaluate.py" report "$lab/records.jsonl"
```

For isolated replay, prepare the pinned compiler image with `sandbox.py prepare --scratch <workspace-scratch>`. Run `controls.py` and `evaluate.py references` from the same folder. Score the archived replies with `evaluate.py replies --replies records.jsonl --reviews source-reviews.json --out <workspace-scratch>`, using paths to the files in this folder. Source reviewers recorded reply hashes and whether the source was eligible for isolated checks. The verifier uses disposable nonroot Docker containers with no external network, no repository mounts, checked process and file limits, and timeouts. The rootless daemon lacks aggregate cgroup limits. WASI ran with Node 22.24.0 inside the container.

To repeat inference, download the hash-pinned artifacts from the [existing setup](../../open-model/README.md#how-to-repeat-the-run). Start the local server using the arguments in `protocol.json` and use `experiment.py preflight` followed by `experiment.py capture --out <fresh-workspace-scratch>`. Each request receives one independent answer. Public CI does not run these model requests.
