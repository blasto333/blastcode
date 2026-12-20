# Can a small model handle a mix of everyday programs?

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blasto333/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

Ask a model to print two lines. Does it know where one ends and the next begins? On one exercise it gave us a shopping count and the last item on the list. With named inputs it inserted one extra space before `figs`. That answer failed.

We tried **32 new reading exercises** and **32 new writing requests**. The goal from the [plan](../../PLAN.md#development-priorities) is at least 80% on each skill. With 32 tasks that means 26 correct. We chose the guides and froze the compiler before seeing the new answers.

[SmolLM2 tried the same tasks](SMOL.md) without extra training. The shorter guides also helped it read and write Blasto.

## Reading

| Setup | Words /8 | Choices /8 | Helpers /8 | Loops /8 | Exact /32 | Input tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide and positional arguments | 4 | 2 | 4 | 3 | 13 | 82,570 | 170 |
| Reading guide and named arguments | 2 | 6 | 5 | 4 | 17 | 9,037 | 190 |
| Same named prompts with text LoRA | 3 | 6 | 4 | 6 | 19 | 9,037 | 188 |

On the 13 programs that printed several lines the three setups got 1, 6 and 7 right, respectively. On the other 19 programs they got 12, 11 and 12. Naming inputs and using the shorter guide changed two things together. Across all 32 programs, that gained eight answers and lost four.

With the named prompts, LoRA gained `filename`, `laps` and `plants`. It lost `palette` when it printed `True` instead of `true`. Nine tasks defeated all three setups. The adapter hurt reading in the [earlier study](LABELS.md). Leave it optional. Do not rely on a model to predict exact output when you can safely run the program.

## Writing

The short guide improved complete first answers from **10 to 18**, with eight gains and no losses. It also used about 74% fewer input tokens. Consider a book title and a byline. The public-guide answer printed `by ` and the author on different lines. The short-guide answer put them in one `print` and got all five cases right.

| First answer | Built /32 | Inputs /160 | Words /8 | Choices /8 | Helpers /8 | Loops /8 | Complete /32 | Input tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide | 16 | 53 | 0 | 7 | 1 | 2 | 10 | 82,041 | 2,574 |
| Short guide | 22 | 93 | 2 | 8 | 4 | 4 | 18 | 21,689 | 1,918 |
| Same short guide with text LoRA | 19 | 79 | 1 | 7 | 4 | 3 | 15 | 21,689 | 2,388 |

With the public guide, `pencilcase`, `gloves` and `nickname` ran out of tokens while listing tests. All short-guide answers without LoRA finished. Some still lacked `main`. With LoRA, `aisles` and `pencilcase` hit the limit. LoRA lost `byline`, `inbox` and `readinglog` from the short-guide first answers and gained none.

### One compiler pass on copies

| Setup | Built /32 | Inputs /160 | Complete /32 | Newly solved |
| --- | ---: | ---: | ---: | --- |
| Public guide | 19 | 63 | 12 | `readinglog` and `warmdays` |
| Short guide | 24 | 98 | 19 | `warmdays` |
| Short guide with text LoRA | 19 | 79 | 15 | None |

The compiler expanded simple `+=` assignments in the three newly solved replies. It also helped `locker` compile, but the answer still printed three lines where the request asked for one. The model missed the last gate in `closedgate` with all three setups. A wrong answer can be valid code. The targets agreed on every input’s pass or fail status for programs that built.

**Recommendation.** Give an agent the [short writing guide](contexts/short-v3.txt) for a mix of tasks. Check how many lines it prints, try the last item in a loop and look for a complete `main`. Use [the text guide](contexts/text-v2.txt) as a separate option for text work. This trial did not measure automatic guide selection. Keep the current LoRA off by default.

After this run we clarified how to print a label and a value together in the public guide. We also added a [missing main hint](../../docs/ERROR_HELP.md#missing-main). Neither change contributed to the scores here. Test the revised public guide on new tasks.

## How we measured

- Independent authors wrote the [reading programs](mixed-reading.json) and [writing requests](mixed-writing.json) using the language reference. They did not see prior benchmark scores or tasks. No reference program repeats an earlier one or a training source after trimming outer whitespace. The operations and topics can overlap. All 32 reading outputs and all 160 writing inputs matched the reference programs on Linux and WASI. Keep these programs and model replies out of training.
- We used Qwen2.5-Coder-1.5B-Instruct Q4_K_M with llama.cpp b8076, four CPU threads, one slot, a context of 4,096 tokens, temperature zero and seed 42. Each request got one answer with a budget of 64 tokens for reading or 384 for writing. We used the same weights with the earlier [text LoRA](text-adapter.json) for a separate comparison. No tools or hidden answers were given to the model.
- The untuned baseline used only the [public llms.txt](contexts/labels-public.txt) and the task. We checked that the live file matched the saved copy. For the shorter guides, we used the same [reading guide](contexts/reading.txt) and named parameters for all reading tasks and the same [short guide](contexts/short-v3.txt) for all writing tasks. We did not select a guide for each problem. Reading allows a final newline. All other characters have to match exactly.
- We reviewed writing answers before compiling them with the [source preview](https://github.com/blasto333/blasto/tree/e3c66f52b14c6c164cff8fd99ae85c3a8852b25e). We stripped one optional outer code fence. For each task we tested five inputs on both native Linux and WebAssembly with WASI. An input passes only if both targets print the exact answer followed by a newline and exit successfully.
- A complete solution needs all five inputs, the ordered argument types, a finished reply and passing inline tests if present. We also [reviewed](mixed-review.json) required helpers and loops in the remaining candidates. Each entry identifies a task and the exact answer by SHA-256. A helper must have the requested name and types and be called as requested. A loop must do the work the request specified. Changing a local parameter name alone does not fail a solution.
- We applied at most one round of compiler suggestions to copies. We reviewed those copies before execution. No extra model requests, retries or hints from the hidden cases were allowed. Count answer tokens once. Failing and truncated replies stay in the denominator.

## Check the saved results

From the repository root with Python 3.12, run the commands below. They reconstruct the [192 replies and edits](mixed-records.jsonl), check the prompts and scores and reproduce the [summary](mixed-results.json). These checks use the recorded data and do not run the generated programs. The records cannot independently establish which model produced the answers.

```bash
set -e
b=benchmarks/open-model
python3 -B "$b/test_labels.py"
work=$(mktemp -d)
python3 -B "$b/labels_records.py" --mixed unpack "$b/mixed-records.jsonl" "$work/replies"
python3 -B "$b/mixed_summary.py" "$work/replies" > "$work/report.json"
diff -u "$b/mixed-results.json" "$work/report.json"
```

## Repeat with a local model

Use the [pinned server](README.md#how-to-repeat-the-run), Rust 1.88, Node 24 and the WASI target. Set `cli` to the absolute path of a release build at `e3c66f5`. Start the untuned model. In Bash from the repository root run the following commands.

```bash
set -e
b=benchmarks/open-model
out=$(mktemp -d)
function ask_mixed_model() {
  local run="$1" guide="$2"
  shift 2
  python3 -B "$b/generate.py" --mixed --model qwen2.5-coder-1.5b-instruct \
    --context "$b/contexts/$guide.txt" --out "$out/$run" "$@"
}
ask_mixed_model read-baseline labels-public --read
ask_mixed_model read-named reading --read --bind
ask_mixed_model write-baseline labels-public
ask_mixed_model write-short short-v3
```

Restart the server with the same settings and `--lora` pointing to the [text adapter](text-adapter.json) after verifying its SHA-256. Run `ask_mixed_model read-adapter reading --read --bind` and `ask_mixed_model write-adapter short-v3`. Stop the server.

**Review every writing answer first.** Use an isolated disposable machine without private files, network or credentials. To replay saved answers instead, set `out="$work/replies"` and skip creating new copies.

```bash
for key in baseline short adapter; do
  python3 -B "$b/correct.py" --mixed --suggest --blasto "$cli" \
    --reviewed "$out/write-$key" --out "$out/write-$key-after"
done
```

**Read the changed copies too.** These commands run the reviewed programs and generate a list for source review.

```bash
for run in "$out"/read-*/; do
  python3 -I "$b/read_score.py" --mixed "$run" > "${run%/}.json"
done
for run in "$out"/write-*/; do
  python3 -I "$b/score.py" --mixed --blasto "$cli" --reviewed "$run" > "${run%/}.json"
done
python3 -B "$b/mixed_summary.py" "$out" --review-template > "$out/review.json"
```

For each key in `review.json`, match the ID and hash with the answer in that run. Replace `null` with `true` if it meets the helper or loop requirement, or a short reason in quotes if it fails. To recheck the saved scores with the original decisions, copy `mixed-review.json` from the benchmark directory over the template. Compare results and report differences.

```bash
python3 -B "$b/mixed_summary.py" "$out" --blasto "$cli" --review "$out/review.json" > "$out/report.json"
diff -u "$b/mixed-results.json" "$out/report.json"
```
