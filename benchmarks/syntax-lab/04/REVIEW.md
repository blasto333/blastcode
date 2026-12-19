# Session 04 · Keep `str` and `bool`

**Keep the current names.** On all 12 boolean-only repairs, Qwen restored `bool` correctly in the short condition. It also wrote `bool` in every long condition, where `boolean` was required. Long names gained two reading answers and one unaided program. The repair losses crossed the frozen stopping threshold of three net losses on any primary skill, so we stopped after one local model.

Text alone gave a weaker signal. Reading tied. Long names gained one text program and lost one text repair. This comparison gives little reason to change `str` independently. The findings are exploratory and specific to this model, these prompts and these public exercises.

## Paired results

Each cell under a type group shows short then long. Gains are exercises solved only with long names. Losses are exercises solved only with short names.

| Skill | Text only /12 | Boolean only /12 | Both types /8 | Total /32 | Gains | Losses | Sign test p |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Exact reading | 7 → 7 | 7 → 8 | 5 → 6 | 19 → 21 | 2 | 0 | 0.50 |
| Complete first program | 6 → 7 | 6 → 6 | 4 → 4 | 16 → 17 | 1 | 0 | 1.00 |
| With one compiler pass | 7 → 9 | 6 → 6 | 4 → 4 | 17 → 19 | 2 | 0 | 0.50 |
| Safe repair | 4 → 3 | 12 → 0 | 5 → 0 | 21 → 3 | 0 | 18 | 0.0000076 |

Neither spelling reached the project target of 26/32 for reading or writing. The reading gains were `radio`, where the long condition predicted the right negation, and `parcel`, where it kept the line break. We compared the exact output, allowing one optional final newline.

**Writing.** Both arms built 21/32 directly and 23/32 after compiler help. The first programs passed 95/166 inputs with short names and 98/166 with long names. After the compiler pass they passed 100/166 and 108/166. Each input counts once and must pass on both targets. There were no target disagreements.

- The only unaided gain was `attic`. The long answer replaced underscores with spaces in the right direction. In both arms the compiler suggested changes only for `audit` and `campsite`. After review, the first change fixed both answers. The second fixed both uppercase calls, but only the long answer printed the required space.
- We reviewed every reply before compilation and allowed one outer Markdown fence for code. We checked input types and order, required helper signatures and actual use, loops, and all outputs. Both `woodshop` answers passed all five inputs but omitted the required helper. Of seven requested helpers, only `hiking` produced a complete solution in either arm. Both `freethrows` loops failed to parse. No model-assisted retries were used in writing. All first answers finished within budget.
- **Mixed spelling** means at least one short and one long annotation in a single answer, even across types. String literals and comments do not count. None of the 64 first programs mixed spellings. The long `pencilcase` answer used only the opposite spelling, `bool`. It also omitted the required helper. Reading predictions contain no program to classify.

**Safe repair.** We masked one type per reading program with `TYPE` and asked for the complete file once. Each arm was told the same intended meaning. Only the assigned type may replace the mask. After removing one optional outer fence and allowing one optional final LF, a pass must restore the exact verified source. Thus the accepted compiler input is identical to the copy already checked on both targets. All other bytes and external test cases stay protected. No failed edit was applied or run. This tests a localized edit with known intent. It says little about diagnosing a bug or deciding what missing data should mean.

- Grouped by the **missing type**, complete safe repairs scored 5/16 versus 3/16 for text and 16/16 versus 0/16 for booleans. This includes four dual programs per missing type. Without any presentation allowance, 7/32 short and 1/32 long replies were byte-exact.
- Across 64 repairs we found **zero mixed spellings** under the frozen, case-sensitive definition. In 20/32 long answers and 0/32 short answers, the recognized annotations used only the opposite convention. That includes every long answer with a boolean annotation. An invalid capitalized `String` is neither tested spelling. It occurred in 8 short and 16 long repairs, including 3 and 8 respectively alongside `bool`.
- As a follow-up description of failures, 4 short and 10 long answers made only a wrong one-word substitution. Another 7 short and 19 long answers went beyond that slot. For instance, three long boolean-only repairs also changed a protected `boolean` to `bool`. These counts do not change the strict scores.

## Token cost

The measure includes failed attempts. Each figure is the sum of prompt and answer tokens divided by complete successes. Compiler checks added no model calls.

| Skill | Short | Long |
| --- | ---: | ---: |
| Reading | 473.5 | 428.4 |
| Writing | 920.6 | 866.9 |
| Writing after compiler help | 866.5 | 775.7 |
| Safe repair | 262.3 | 1,837.7 |

## What was held fixed

The [session rules](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) specify [900e0cb](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a) for compiler and data. The [plan frozen before inference](https://github.com/blasto333/blasto/blob/6cc40f9b67d270a34bf619d676309eb72fe6c4a5/benchmarks/syntax-lab/04/protocol.json) fixes the 96 pairs, source and case hashes, exact request hashes, scoring and decision rules. [study.py](study.py) reconstructs the requests. Every exercise came from [open-model](../../open-model/).

- The sample covers 64 distinct public exercises. Repair reuses the 32 reading programs. Within each skill, 12 exercises use only text annotations, 12 only boolean and 8 both. These groups refer to type names in source, regardless of what gets printed. Dual cases change both names together.
- We excluded 103 reading rows with neither type. Writing excluded 40 without saved source, 78 with neither type and one with a different set of type names in the request and source. No selected source or request matched the 496 training rows after trimming. We ranked the remaining 161 reading and 241 writing IDs by hash within each group. Only one boolean-only and one dual writing exercise remained unused.
- Tasks share patterns. Reading and repair each cover 13 branching, 7 helper, 7 text operation, 3 loop and 2 other programs. Writing covers 12 branching, 7 helper, 9 text operation, 1 loop and 3 other programs. These broad groups overlap across skills. Treat the two-sided exact sign tests on discordant pairs as descriptive. Related public exercises limit generalization.
- [spellings.py](spellings.py) accepts the assigned spellings only at recognized type positions. It rejects other uses of those bare identifiers as ambiguous. It skips comments and literals. All 64 alternatives lowered byte for byte to their original sources. Each filter rejected the other spelling on every reference. Both arms then use the same Blasto compiler. This preserves the numeric names, values, ranges, checks and branches. The filter is limited to this experiment.
- One untuned local Qwen2.5-Coder-1.5B-Instruct Q4_K_M answered each request independently, alternating which arm went first. Reading used the existing reading examples and named inputs. Writing used the four existing focus-write examples and exercise request. Repair used the type sentence from short-v3 and damaged source. Saved answers, test cases and writing solutions stayed out of the requests.
- Reference verification ran each identical lowered source once per target. All 32 reading and 166 writing inputs matched on native Linux and WASI. The first reference pass hit a process limit because the host left namespace helpers unreaped. After adding cleanup and setting a bounded 512-process user limit, we repeated the full reference pass successfully. No inference was repeated.

## Audit and reproduction

[records.jsonl](records.jsonl) contains untrusted model text. The [results](results.json) include individual gains and losses, prompt and answer totals, and combined tokens per success across all attempts. A compiler pass costs no model tokens. To verify every frozen request and recount the records without compiling replies or running a model, use Python 3.12 from the repository root.

```sh
cd benchmarks/syntax-lab/04
python3 -B study.py
python3 -B audit.py | diff - results.json
python3 -B -m unittest test_spellings test_audit
```

To reproduce the local measurements, build the pinned snapshot with Rust 1.88.0 and `cargo build --release --locked`. Install the `wasm32-wasip1` target. We used Blasto 0.4.0 from source, Node 24.22.3, Python 3.12.14 and Linux x86-64 on an Intel Xeon Platinum 8573C. Use the [pinned model and server](../../open-model/README.md#how-to-repeat-the-run) with the published checksums. Our llama.cpp b8076 server used the documented loopback command with `--offline --no-cache-prompt`, one slot, four CPU threads and 4,096 context tokens. Temperature was zero with seed 42, a 64-token reading limit and 384 for code. Hardware can affect replies.

1. From this directory, opt into inference with `python3 -B study.py --generate "$out/replies"` where `out` is an absolute path to a new private directory outside the repository. Use `python3 -B measure.py --collect "$out/replies" > "$out/raw.jsonl"`. Keep local inference out of CI.
2. Read all code before compilation. The [isolated runner](isolation.py) uses Bubblewrap 0.12.0, Linux user namespaces, prlimit and Debian x86-64 system paths. Each invocation has fresh temporary storage, no network, no credentials, no checkout, read-only inputs and bounded time, CPU, memory and output. Run `python3 -B -m unittest test_isolation test_evaluate` first. Stop if isolation fails. Verify the reviewed references with `python3 -B measure.py --reviewed-references`.
3. For each writing answer, record a review under the exercise key, arm and `first` in a private JSON file. Each review needs the SHA-256 of the UTF-8 raw text as `sha256`, a `safe` boolean and, for helpers or loops, `requirements_ok` for the actual use of the requested construct. Use `python3 -B measure.py --records "$out/raw.jsonl" --reviewed-writing "$out/review.json" > "$out/first.jsonl"`.
4. Inspect every compiler suggestion separately. Reject changes to tests or unrelated code. Add a `corrected` review for each suggestion with the digest of that exact suggested copy. Run `python3 -B measure.py --records "$out/first.jsonl" --reviewed-copies "$out/review.json" > "$out/final.jsonl"`. No other source edits are allowed. Run `python3 -B audit.py "$out/final.jsonl"` to compute the totals for that run.

An independent reviewer reconstructed the 192 requests and recounted all 18 result groups from the saved records. The totals, failures and stopping decision agreed. All 21 local session tests passed.

All files are research artifacts. The public language, guides, examples, packaging and website are unchanged. No live repair, deployment or release was performed.
