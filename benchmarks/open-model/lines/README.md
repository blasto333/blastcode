# Can an assistant follow more than one printed line?

A locker tag should say `Locker 16` on the first line and `Tia` on the second. If an assistant gives only the locker number, the answer is incomplete. Try one small change. Show a different program that prints two lines, with its answer, before asking about the locker.

[Choose a GitHub Actions recipe](../RECIPES.md) · [Train a reading adapter](FIT.md) · [See the earlier results](evidence/)

## What the suite checks

Use [the source compiler](../../../README.md#install-from-source). The released 0.4.0 compiler cannot run these TypeScript-style programs. All 84 original inputs and the 60 extra inputs for seed 42 passed on native Linux and WASI. The [earlier model results](evidence/) use a different grammar. No model scores are available for these new prompts yet.

- **Reading** asks for all the output of [24 programs](read.json). Public uses [llms.txt](../evaluation/llms.txt) and positional inputs. Short uses [brief instructions](../evaluation/focus.txt) and named inputs. Example adds just the worked example below to Short. Answers must match exactly, allowing one optional newline at the end.
- **File lookup** asks [24 questions](find.json). Each menu has four names. Map adds [signatures](signatures.json) checked against the live and saved project map. Compare free answers with a fixed list in both settings. A valid filename can still be the wrong choice. The scorer never opens a path supplied by a model.
- **Writing** asks for [12 new programs](write.json) using the requested inputs in order. Each has five test cases that stay out of the prompt. Check the names, types, included tests and exact output on both targets. Read the source to confirm the two required helper calls and two required loops. Review any compiler suggestions separately.

The [worked example](study.py) uses `Mia` and `7` as inputs.

```blasto
function main(name: string, cups: u32): void {
    console.log("Guest ", name);
    console.log("Cups ", cups);
}
```

```output
Guest Mia
Cups 7
```

## Run it in Actions

After merge, use **Check Blasto reading and file choices** on `main`. Start with `controls` for the handwritten examples. Pick a single model or `local-six` for the seven settings above. Each job saves a report and the raw answers for 14 days. PRs audit the saved results and map without making model calls.

For a new set of inputs, choose seed `42`. The workflow checks all 84 original inputs and then 60 more, five per writing task. Mondays at 06:37 UTC use a rotating seed. [The generator](extra_cases.py) calculates answers independently of the Blasto code. It repeats some boundary cases and cycles after 1,040 seeds. The extra inputs check the same rules. They do not add independent projects.

For writing, run **Benchmark Blasto models** with suite `lines`. Choose `paired` to compare the public guide with the [four writing examples](../evaluation/cards.txt). This workflow's `all` option uses [two reading examples](../evaluation/reading.txt) and the opening line of `main` for writing. Use **Check Blasto reading and file choices** for the specific two-line example above. Follow the [review and scoring steps](../compact/ACTIONS.md#review-and-score-writing). Score the same reviewed replies twice with seeds `0` and `42` for the original and replacement inputs. This takes no more model calls. Keep the two reports separate.

For training and a paired report, follow [the adapter recipe](../compact/ACTIONS.md#compare-writing-before-and-after-training). Keep both score runs on the same seed. These owner-only runs use CPU models. The general benchmark also offers hosted providers with explicit cost approval.

## Rebuild the reports offline

From the repository root using Python 3.12 or later, run the offline tests and reconstruct the [archived scores](evidence/). These checks never execute a reply.

```sh
set -eu
d=benchmarks/open-model/lines
python3 -IB -m unittest discover -s "$d" -p 'test_*.py'
python3 -IB "$d/archive.py" reading | cmp - "$d/evidence/results.json"
python3 -IB "$d/writing.py" | cmp - "$d/evidence/writing/results.json"
python3 -IB "$d/archive.py" paired | cmp - "$d/evidence/paired.json"
python3 -IB "$d/archive.py" paired42 | cmp - "$d/evidence/paired42.json"
```

## Run the current suite locally

The [reading design](design.json) and [paired design](pair-design.json) pin the current prompts. The live scoring tools reject earlier journals. Use [the pinned models](../compact/models.json), llama.cpp b8076, temperature zero, seed 42, one slot and four CPU threads. Set a 4,096-token context with at most 64 tokens per reading or file answer and 384 for writing. Each request starts a fresh chat.

For a new run, use Linux x86-64 with the source compiler built using Rust 1.88.0, the `wasm32-wasip1` target, Node 22+, and bubblewrap with working user namespaces. The last two commands download and run the selected local model and report its scores.

```sh
set -eu
d=benchmarks/open-model/lines
out=$(mktemp -d)
python3 -IB "$d/index.py" target/release/blasto | cmp - "$d/signatures.json"
python3 -IB "$d/check.py" --blasto target/release/blasto | cmp - "$d/controls.jsonl"
python3 -IB "$d/check.py" --seed 42 --blasto target/release/blasto > "$out/extra.jsonl"
python3 -IB "$d/study.py" qwen15 "$out/qwen15.jsonl"
python3 -IB "$d/results.py" "$out" --model qwen15
```

After [training](FIT.md), run `python3 -IB "$d/paired.py" --adapter "$out/reader.gguf" --weights qwen05.gguf --out "$out/comparison"` with the paths from that run. Inspect each journal as text before using [replay_pair.py](replay_pair.py). Use `--help` for the required run number, reviewed digest, compiler and fresh output directory. Omit `--seed` to reproduce the original inputs, then repeat with `--seed 42` for the replacement set. Check each suggested edit before passing its own digest. Use [compare_scores.py](compare_scores.py) on those two final score directories as shown in the [offline check](../compact/ACTIONS.md#compare-writing-before-and-after-training).

## Add a new suite

1. Keep this snapshot unchanged. Pick a different everyday task. For example, a caller wants a shop to close exactly at 6. Write down what should happen at 5, 6 and 7 before asking a model.
2. Use [read.json](read.json) for source and predicted output, [find.json](find.json) for a lookup question and [write.json](write.json) for separate writing tasks with input types and five tests. Keep reading, writing and practice problems distinct. Use the [practice comparison](test_study.py) to catch similar code and check related ideas by hand.
3. Build a new suite in its own folder and give it a new name in [the selector](../compact/bench.py), [benchmark workflow](../../../.github/workflows/benchmark.yml) and tests. Save the prompts, models, labels, inputs and reference checks in a PR. Leave the original design and results intact.
4. Run the handwritten programs on both targets. Compare the old and proposed settings on the same unseen tasks before drawing conclusions. For a larger follow-up, use at least 32 new tasks per skill, three families and two sizes each. See the [experiment protocol](../EXPERIMENTS.md).
