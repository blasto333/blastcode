# Keep `fn`

Session 03 compared `fn` with `function` using local Qwen2.5-Coder-1.5B-Instruct Q4_K_M. The alternative fell short of the predeclared advance rule, which requires at least 26/32 on reading and writing and a material paired gain. Both arms used the same pinned compiler. [Frozen plan](protocol.json) · [Shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md)

| Outcome | `fn` | `function` | `function` only | `fn` only |
| --- | ---: | ---: | ---: | ---: |
| Exact reading output | 5/32 | 6/32 | 2 | 1 |
| First writing reply builds on both targets | 21/32 | 17/32 | 0 | 4 |
| Complete first writing reply | 13/32 | 13/32 | 0 | 0 |
| Complete after up to one compiler edit round | 16/32 | 16/32 | 1 | 1 |
| Safe repair on both targets | 32/32 | 32/32 | 0 | 0 |
| Exact restoration of repaired source | 32/32 | 32/32 | 0 | 0 |

`function` gained `crosswalk` and `archery` and lost `wordends` in reading. Its four first-build regressions were `framesize`, `hillwalk`, `lampswitch` and `seedtrays`. After one compiler-only round, `magicword` passed only with `function` and `billboard` only with `fn`. Exact two-sided paired p was 1.00 for reading and 0.125 for first builds. The other success comparisons were tied in aggregate. [Pair IDs, uncertainty and counts](results.json)

All writing and repair replies used an outer Markdown fence. The frozen scoring rule allows one fence for those two skills. Each reading arm reached the completion limit twice, and all four responses counted as failures. The repair scores reached the ceiling on this guided typo task. Both arms restored the original code, preserved the rest of the file, and passed all five saved inputs for each case on native and WASI.

**Unrelated JavaScript or TypeScript forms appeared in 0/96 replies per spelling.** Reviewers checked the raw responses as well as the recorded patterns. The `function` `lampswitch` reply used a C-family ternary, and the `fn` `paintcode` reply used Rust forms such as `String::new`. Two `function` writing replies used single-quoted literals that the strict adapter rejected. Those failures remained in the writing denominator. [Reading replies](reading-replies.jsonl) · [Writing replies](writing-replies.jsonl) · [Repair replies](repair-replies.jsonl)

| Tokens per first success | `fn` | `function` |
| --- | ---: | ---: |
| Reading | 2,030.8 | 1,691.5 |
| Writing | 1,835.3 | 1,832.5 |
| Safe repair | 714.6 | 714.6 |

Reading scores across words, choices, helpers and loops were `2/2/0/1` for `fn` and `1/4/0/1` for `function`, with eight exercises per group. First complete writing scores by formatting, conditions, loops and helpers were `1/6/2/4` for both. Safe repair reached `8/8` in each of its four groups with both spellings. The three skills retained all 32 pairs each. Prompt and completion tokens and individual outcomes are saved for every response. [Results and audit records](results.json)

## Controls and preflight

The experiment uses 32 fresh-reading-v2 rows, 32 fresh-writing-v2 rows and 32 focus-writing rows for repair. Records use suite-qualified IDs because two bare IDs recur across suites with different programs and tasks. There were zero exact source or task matches across the selected pools or against the 496 saved training rows. Related families, public exercises and a single model make this an exploratory comparison.

Reading uses `contexts/reading.txt`. Writing and repair use `contexts/short-v3.txt` with its one example test omitted in both arms. Examples and request text change at the declaration tokens only. The adapter rejects the opposite declaration keyword and ambiguous source boundaries. Each pair compiles with the same pinned Blasto binary after exact normalization.

All 96 distinct trusted programs and 352 saved inputs passed exact checks on native Linux and WASI. Both keyword arms normalized to identical bytes, so each trusted file was built once per target. All 32 corruptions were rejected at the intended line. The prompt gives a fixed, hand-authored hint about the misspelled callee. The pinned compiler gave the parse error `` expected `}` `` at that line for all corruptions. The repair comparison measures guided one-line edits with a fixed fault location.

Each generated program was read before compilation. Hash-bound reviews identify the exact inspected candidate. The offline container has a disposable filesystem and bounded processes, memory and time. It has no access to the checkout or credentials. Native and WASI had identical stdout, stderr and exit status across 510 first-reply executions and 55 compiler-only executions per target. [Runtime and preflight counts](preflight.json) · [Sandbox wrapper](sandbox.sh) · [Validation logs](validation.jsonl) · [Compiler-edit logs](compiler-validation.jsonl)

## Reproduce the scores

The saved JSONL replies are untrusted text. To rebuild the report offline, unpack the three reply files into a fresh scratch directory and read the saved reviews and validation logs. The report command only reads data.

```sh
session=benchmarks/syntax-lab/03
audit=$(mktemp -d)
python3 -I - "$session" "$audit" <<'PY'
import json
from pathlib import Path
import sys

session, audit = map(Path, sys.argv[1:])
for skill in ("reading", "writing", "repair"):
    with (session / f"{skill}-replies.jsonl").open(encoding="utf-8") as replies:
        for line in replies:
            row = json.loads(line)
            key = f"{row['skill']}-{row['id']}-{row['condition']}"
            (audit / f"{key}.json").write_text(line, encoding="utf-8")
PY
python3 -BI "$session/evaluate.py" report --raw "$audit" \
  --review "$session/source-reviews.jsonl" --validation "$session/validation.jsonl" \
  --edit-review "$session/compiler-reviews.jsonl" --edit-validation "$session/compiler-validation.jsonl" \
  > "$audit/results.json"
cmp "$session/results.json" "$audit/results.json"
```

For fresh execution, start the pinned local model and use `experiment.py infer --skill <skill> --out <fresh-scratch>` for each skill. The runner verifies the requests and scorer inputs against the committed freeze. Inspect the fresh replies and supply a new hash-bound review before preparing any candidate batch. Preflight, review, approved batches and compiler-only edits have separate evaluation commands. [Model recipe](../../open-model/README.md#how-to-repeat-the-run) · [Session runner](experiment.py) · [Evaluation commands](evaluate.py)
