# Repeat the four-way comparison

Start with the [Linux build and isolation requirements](README.md). Run the commands below in this directory. The new experiment adds a standard TypeScript control and changes the frontend while holding the TypeScript-style Blasto answers fixed.

| Label | Prompt and answers | Checking |
| --- | --- | --- |
| current | Original current Blasto | Blasto |
| familiar | Original TypeScript-style Blasto with familiar APIs | Original frontend → Blasto |
| typescript | New standard TypeScript translations of the same 96 tasks | TypeScript 5.9.3 with strict checking and no emit |
| expanded | Exact same answers as familiar, including mistakes | Expanded frontend → Blasto |

The original [syntax-only comparison](../REPORT.md) also measured TypeScript-style syntax with Blasto calls. Here both dialect runs use the familiar APIs to keep calls like `console.log` aligned with standard TypeScript. The expanded column reuses the familiar reading predictions and timing. Count these requests only once when totaling generation costs.

## Inspect results offline

[records.jsonl](records.jsonl) supplies the original replies. [replay.jsonl](replay.jsonl) records the three Blasto evaluations by model, arm and task ID. [typescript.jsonl](typescript.jsonl) contains the new predictions, timing, compiler diagnostics and scores. All model text is **untrusted data**. Keep all evaluation material out of training.

```sh
out=$(mktemp -d)
python3 -B typescript_control.py verify
python3 -B -m unittest test_study test_compare
python3 -B four_way.py | diff -u four-way.csv -
python3 -B four_way.py --pairs > "$out/pairs.json"
```

Each row in [four-way.csv](four-way.csv) summarizes one model, skill and arm. Pairs include task IDs gained and lost for shared metrics. Missing columns are inapplicable. Reading `correct` compares replies with the original answer, allowing one optional final newline. TypeScript readings rely on the same hand-computed oracles as the tested Blasto counterparts.

For writing and one-line repairs, `checked` requires a complete, accepted answer and a clean static check. A TypeScript script may pass without a main function. Even a comment-only script can pass this check. The additional `contract` column requires the requested parameter types and names in order, and a complete entry point. In TypeScript we require a single implemented function declaration with explicit primitive parameter types and explicit `void` result as in the guide. This is stricter than TypeScript, which can infer the return type. The `types` and `names` columns report the component checks. Blasto reads signatures from built programs. On this run the same programs passed Blasto checking and both builds.

Only Blasto receives build, output and complete solution scores. Every case must pass on native Linux **and** WASI for `behavior`. A complete solution needs both behavior and contract. For the same one-line edit rule as before, only the specified line can change. A clean static check cannot establish that a repair changes the behavior.

## Recheck the programs

Use the [frontend setup](../README.md) and a disposable offline environment. These steps validate trusted references and prepare untrusted text for review.

```sh
python3 -B isolate.py
python3 -B compare.py --jobs 3 references
python3 -B compare.py prepare > "$out/review.jsonl"
```

Inspect both fields of every pair per the [review procedure](README.md#review-before-compiling). Put only approved pair hashes into a new `$out/approved.txt`. The hash covers both proposed and translated source. Current and familiar start from the saved raw replies, ignoring prior approvals and scores. Expanded repeats the familiar replies without modifications. Identical safe pairs can share a test run on the same task.

```sh
python3 -B compare.py --jobs 3 replay --reviewed "$out/approved.txt" > "$out/replay.jsonl"
python3 -B four_way.py --replay "$out/replay.jsonl" | diff -u four-way.csv -
```

The TypeScript control never emits or executes model code. [static.mjs](static.mjs) creates a fresh in-memory program per answer using the standard compiler, strict checking and `noEmit`. Only the pinned ES2022 and DOM declaration libraries are supplied. Imports, external references and compiler suppression directives are disallowed. No project discovery, external modules or Node type packages. To repeat the static checks on saved replies run

```sh
python3 -B - > "$out/raw-ts.jsonl" <<'PY'
import json
from score import FIELDS
with open("typescript.jsonl") as records:
    for row in map(json.loads, records):
        print(json.dumps({k: row[k] for k in sorted(FIELDS)}))
PY
python3 -B compare.py typescript "$out/raw-ts.jsonl" > "$out/ts.jsonl"
python3 -B four_way.py --typescript "$out/ts.jsonl" | diff -u four-way.csv -
python3 -B four_way.py --pairs --replay "$out/replay.jsonl" --typescript "$out/ts.jsonl" | diff -u "$out/pairs.json" -
```

## Repeat the 576 new model requests

[Commit bcd5ed7](https://github.com/blasto333/blasto/commit/bcd5ed7749bcb5e88f5078d40d14f867c0c1a0a5) froze these requests before collecting answers. [real_tasks.py](real_tasks.py) preserves task IDs, English requirements, cases and repair line numbers. It maps precise integers to `number`, spells integer division with `Math.trunc`, joins multiple output pieces without spaces and preserves the ASCII case rule on the accented reading example. These edits apply to authored fixtures only. The guide and tasks identify standard TypeScript. New generation has the same example structure, settings, limits and [six model files](models.json).

Follow the original [download and local server commands](README.md#repeat-local-inference) using a fresh output directory. In the loop replace only the collector invocation with

```sh
python3 -B typescript_control.py collect --model "$model" --weights "$weights" \
    --out "$out/raw/$model.jsonl"
```

Then use `python3 -B compare.py typescript "$out"/raw/*.jsonl > "$out/ts.jsonl"` and supply that file with `--typescript` to both summary commands. A fresh run may change predictions and timing. No hosted models, credentials, training or public CI model calls are needed.
