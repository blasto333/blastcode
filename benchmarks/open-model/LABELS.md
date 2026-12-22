# Can a small model follow an exact request?

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

Ask for `"express"` or `"local"` by name. When a train code started with EX, our model first printed the letters `EX`. With quotation marks around the two output words, it printed `express`.

On 24 new requests, the model solved **5** with the public guide, **7** with the shorter text guide and **11** with the text guide and quotes. Applying one round of compiler suggestions to copies of those last answers brought the total to **16**. The model did not get a second try. Eight tasks still failed. Keep checking the results, especially spaces in labels.

## Reading

We asked for the exact output of [16 different programs](labels-reading.json). A final newline was optional. Every other space, letter and line break counted.

| Setup | Correct /16 | Input tokens | Answer tokens |
| --- | ---: | ---: | ---: |
| Public guide and positional inputs | 7 | 41,026 | 86 |
| Reading guide and named inputs | 13 | 4,225 | 92 |
| Same named prompts with text LoRA | 12 | 4,225 | 89 |

The reading guide and named inputs together gained seven and lost one. On `paint`, the plain model originally printed `red kite` and then `blue kite`. With named inputs it repeated `red kite`. We changed the guide and question format together. See [how to prepare the prompt](../../docs/language/cli.md#ask-what-a-program-prints).

The [text LoRA](EXPERIMENTS.md#text-adapter) lost `postcard` and gained none. It joined two lines and missed the capital letters. It also lost `parcel` and `shelf` on writing with no gains. Keep this earlier adapter off by default. Its training predates the ability to print several pieces on one line. This study does not evaluate retraining with that feature.

## Writing

Each [request](labels-writing.json) has five hidden inputs. Each input must pass on native Linux and on WebAssembly with WASI. The targets agreed on every pass or failure for programs that built. A complete solution must also use the requested parameter types and pass any tests the model included.

| First answer | Built /24 | Inputs /120 | All outputs /24 | Also right types /24 | Complete /24 | Input tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide | 6 | 30 | 6 | 6 | 5 | 61,116 | 1,374 |
| Text guide | 14 | 38 | 7 | 7 | 7 | 11,892 | 793 |
| Text guide with quoted words | 14 | 55 | 11 | 11 | 11 | 11,954 | 760 |
| Text guide with text LoRA, no quotes | 14 | 28 | 5 | 5 | 5 | 11,892 | 615 |

The public guide run hit the token limit on `aisle`. On `jacket`, it got every output right but wrote tests contradicting the request. Quoting the exact words in the text guide run gained `aisle`, `jersey`, `note` and `train` with no first-answer losses. The text guide itself stayed fixed. The quotes were in the user request.

## One compiler pass on a copy

We took the same first answers and tried one compiler at a time. Both versions leave the original file alone. The new version can also suggest `text.lower(name)` and `text.upper(name)` for two common mistakes. It checks the proposed copy before returning the edits. Each row below costs **zero additional model tokens**.

| Guide | Suggestions | Built /24 | Inputs /120 | All outputs /24 | Also right types /24 | Complete /24 | Newly solved / edited |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Public | Earlier | 15 | 35 | 7 | 7 | 6 | 1/9 |
| Public | New | 16 | 35 | 7 | 7 | 6 | 1/10 |
| Text | Earlier | 22 | 63 | 12 | 12 | 12 | 5/8 |
| Text | New | 23 | 68 | 13 | 13 | 13 | 6/9 |
| Text with quoted words | Earlier | 22 | 75 | 15 | 15 | 15 | 4/8 |
| Text with quoted words | New | 23 | 80 | 16 | 16 | 16 | 5/9 |

The extra rules rescued `herb` with both text prompts. This is the same request counted in two runs. The public answer for `jersey` started compiling but printed an extra line. Across all runs, no compiler pass lost a previously complete solution.

After the new suggestions, quoting the words gained five tasks and lost `basket` and `dish`. Both omitted the space after the label. The best run solved all 12 decisions but only four of 12 text changes. Test quoting the entire label including its space on fresh programs.

## What we measured

- The untuned baseline received just [llms.txt from 3c95b15](contexts/labels-public.txt) and the task. Alternatives used the existing [text](contexts/text-v2.txt) and [reading](contexts/reading.txt) guides. Neither the model nor compiler suggestions saw the hidden inputs or answers. We removed one optional outer Markdown fence from writing replies.
- Separate authors prepared the reading and writing tasks without seeing each other's examples, earlier benchmarks, prompts or scores. We fixed the comparisons and suggestion rules before inspecting the tasks. One duplicate reading example was replaced before generation. Operations and themes can overlap. We checked all references on both targets. Keep the tasks and saved replies out of training.
- The quote idea came from an earlier 12-task pilot. None of its scores enter this comparison. In the new tasks the quotes surround only the marked output words. The examples focus on changing case, cleaning text, number comparisons and matching prefixes or suffixes. Results apply to one small model on these requests. The study falls short of the broader [acceptance target](../../PLAN.md#development-priorities).
- We used Qwen2.5-Coder-1.5B-Instruct Q4_K_M with llama.cpp b8076, four CPU threads, one slot, a 4,096-token context, temperature zero and seed 42. Reading allowed 64 answer tokens, writing 384. The server reported the token counts. First answers and edited copies used the new compiler for scoring. Only suggestion generation varied by compiler.

## Check the saved results offline

From the repository root with Python 3.12, run the following commands. They check the [144 first answers and recorded edits](labels-records.jsonl), reconstruct the copies, regrade reading and check the saved writing scores against the replies. The [summary](labels-results.json) lists task IDs, gains, losses, types, tokens and file hashes. Copies carry the original token counts. Count these only once. This checks consistency without proving the origin of replies or executing any model output.

```bash
b=benchmarks/open-model
python3 -B "$b/test_labels.py"
work=$(mktemp -d)
python3 -B "$b/labels_records.py" unpack "$b/labels-records.jsonl" "$work/saved"
python3 -B "$b/labels_summary.py" "$work/saved" > "$work/summary.json"
diff -u "$b/labels-results.json" "$work/summary.json"
```

## Repeat with the model

Use the [pinned local server](README.md#how-to-repeat-the-run), Rust 1.88 with `wasm32-wasip1` and Node 24 on Linux. Build the current source with `cargo build --release --locked`. Set `old` to the absolute path of a separate build at [3c95b15](https://github.com/blastoinc/blasto/tree/3c95b159003a278bb495bb8f87d552990219e1f3). Start with the untuned server. Run these commands in Bash.

```bash
set -e
b=benchmarks/open-model
cli=target/release/blasto
out=$(mktemp -d)
model=qwen2.5-coder-1.5b-instruct
function ask_model() {
  local run="$1" guide="$2"
  shift 2
  python3 -B "$b/generate.py" --model "$model" --labels \
    --context "$b/contexts/$guide.txt" --out "$out/$run" "$@"
}
ask_model read-baseline labels-public --read
ask_model read-named reading --read --bind
ask_model write-guide text-v2
ask_model write-quoted text-v2 --quote
ask_model write-baseline labels-public
```

Stop the server. Restart with the same settings and `--lora` pointing to the [text adapter](text-adapter.json). Check its file hash against `adapter_gguf_sha256`. See [how to train and export it](EXPERIMENTS.md#repeat-the-measurements). Record any different weights as a separate trial.

```bash
ask_model read-adapter reading --read --bind
ask_model write-adapter text-v2
for key in baseline named adapter; do
  python3 -I "$b/read_score.py" --labels "$out/read-$key" > "$out/read-$key.json"
done
```

Stop the server. **Read every writing answer before using a compiler.** Use a disposable offline machine without credentials or private files. To recheck the saved answers instead, set `out="$work/saved"` and skip generating the copies below. For fresh replies run the two passes separately.

```bash
test -x "$old"
for key in baseline guide quoted; do
  first="$out/write-$key"
  python3 -B "$b/correct.py" --blasto "$old" --labels --suggest --reviewed "$first" --out "$first-before"
  python3 -B "$b/correct.py" --blasto "$cli" --labels --suggest --reviewed "$first" --out "$first-after"
done
```

**Review each changed copy before running it.** The next commands execute programs and write scores in the temporary directory. They also check that the CLI reproduces the named reading prompts. Compare the results and report any differences.

```bash
for run in "$out"/write-*; do
  if test -d "$run"; then
    python3 -I "$b/score.py" --blasto "$cli" --labels --reviewed "$run" > "$run.json"
  fi
done
python3 -B "$b/labels_summary.py" --blasto "$cli" "$out" > "$out/summary.json"
diff -u "$b/labels-results.json" "$out/summary.json"
```
