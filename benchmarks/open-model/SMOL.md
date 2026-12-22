# Do the short guides help a second model?

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blasto333/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

**Yes, on these tasks.** Give a small model the [short guide](contexts/short-v3.txt) to write a program. When asking what one prints, use the [reading guide](contexts/reading.txt) and put each input beside its name. Then run trusted code to check the answer.

For example, we asked for a lowercase recipe file name. After a compiler suggestion the model's program built and ran. It still made `Soup.txt` when we wanted `soup.txt`. Only one of five checks passed. Include a capital letter when testing a program that should change the case.

## What changed

We repeated the [same everyday tasks](MIXED.md) with SmolLM2. Each score below is out of 32. The public guide is a [saved copy of llms.txt](contexts/labels-public.txt) from the first trial. The website has changed since then.

| Model without extra training | Exact predictions, public → reading guide with names | Complete programs, public → short guide | After one compiler pass, public → short guide |
| --- | ---: | ---: | ---: |
| Qwen2.5-Coder 1.5B | 13 → 17 | 10 → 18 | 12 → 19 |
| SmolLM2 1.7B | 3 → 9 | 0 → 4 | 2 → 5 |

Both models improved on both skills. Neither reached [the goal of 26 per skill](../../PLAN.md#development-priorities). We reused published exercises to see if the effect carried over to another model. This gives us one more model family and **no new tasks**. We drew one answer per request at one seed. Keep these tasks, answers and tests out of training.

### Reading with SmolLM2

| Guide and inputs | Words /8 | Choices /8 | Helpers /8 | Loops /8 | Exact /32 | Cut off | Input tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public, in order | 2 | 1 | 0 | 0 | 3 | 1 | 92,383 | 182 |
| Reading, named | 3 | 1 | 1 | 4 | 9 | 3 | 10,116 | 419 |

The new setup gained seven answers and lost one. On `chores` it finally printed all three lines, starting with `Feed cat`. On `meeting` it printed `No meeting` twice. We changed the guide and input format together. This comparison cannot tell us which part helped. Reading accepts one optional final newline. A cut-off reply fails.

### Writing with SmolLM2

| Setup | Built /32 | Built with requested types /32 | Inputs passed /160 | All five /32 | Complete /32 | Cut off | Input tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public | 17 | 6 | 11 | 0 | 0 | 4 | 91,553 | 2,955 |
| Short | 19 | 14 | 28 | 4 | 4 | 1 | 23,649 | 2,348 |
| Public, one compiler pass | 19 | 8 | 21 | 2 | 2 | 4 | 0 extra | 0 extra |
| Short, one compiler pass | 21 | 16 | 34 | 5 | 5 | 1 | 0 extra | 0 extra |

- On the first try the short guide gained `paintmatch`, `streetside`, `nickname` and `stickers`. It lost no complete solutions. Four answers that used to build stopped compiling. The [full results](smol-results.json) list every gain and loss.
- Compiler suggestions fixed `aisles` with either guide and `laundry` with the public one. So after the pass the short guide gained four complete programs and lost `laundry`. Neither pass broke a working answer. We counted each model response once.
- All inputs needed the right output and a successful exit on **both Linux and WASI**. Their pass/fail results agreed throughout. A complete program also needed the ordered input types, a finished answer, passing tests if included and the [requested helper or loop](smol-review.json). One short-guide program built with its own test. That test failed.
- The short writing guide saved about 74% of the input tokens. The reading setup saved about 89%, while generating more answer tokens. Compare token counts within a model. The two models split text into tokens differently.

**Follow-up.** [Showing the first line of `main`](INPUTS.md) helped both models use the requested input types on 16 more tasks. Keep LoRA optional. The [Qwen adapter](MIXED.md#reading) improved reading here and hurt writing. We ran SmolLM2 without an adapter.

## Check the evidence offline

Run from the repository root with Python 3.12. This checks the [128 replies](smol-records.jsonl), compiler edits, prompts, scores and source review decisions. It does not run generated code or call a model. Saved records alone cannot prove which model produced them.

```bash
set -e
b=benchmarks/open-model
python3 -B "$b/test_labels.py"
work=$(mktemp -d)
python3 -B "$b/labels_records.py" --mixed-plain unpack "$b/smol-records.jsonl" "$work/replies"
python3 -B "$b/mixed_summary.py" --plain "$work/replies" > "$work/report.json"
diff -u "$b/smol-results.json" "$work/report.json"
```

## Repeat with a local model

Use [llama.cpp b8076](README.md#how-to-repeat-the-run) and save [SmolLM2-1.7B-Instruct Q4_K_M](https://huggingface.co/HuggingFaceTB/SmolLM2-1.7B-Instruct-GGUF/resolve/2d4a76a30b4af41ecd395c35725ac11688d4cfe4/smollm2-1.7b-instruct-q4_k_m.gguf) as `smol.gguf`. Start the server in a separate terminal. Use four CPU threads, one slot and a context of 4,096 tokens.

```bash
set -e
echo "decd2598bc2c8ed08c19adc3c8fdd461ee19ed5708679d1c54ef54a5a30d4f33  smol.gguf" | sha256sum -c -
llama-server -m smol.gguf -c 4096 -np 1 -t 4 -ngl 0 \
  --host 127.0.0.1 --port 18437 --no-webui --alias smollm2-1.7b-instruct
```

Use Bash from the repository root. The generator sends only the selected guide and the task, with temperature zero, seed 42, 64 answer tokens for reading and 384 for writing. No retries, tool calls, test inputs or earlier answers. To try a different model, use a fresh directory and match `model` to the server alias. Record the exact weights and settings.

```bash
set -e
b=benchmarks/open-model
out=$(mktemp -d)
model=smollm2-1.7b-instruct
function ask_plain_model() {
  local run="$1" guide="$2"
  shift 2
  python3 -B "$b/generate.py" --mixed --model "$model" \
    --context "$b/contexts/$guide.txt" --out "$out/$run" "$@"
}
ask_plain_model read-baseline labels-public --read
ask_plain_model write-baseline labels-public
ask_plain_model read-named reading --read --bind
ask_plain_model write-short short-v3
```

Stop the server. **Review every writing reply before compiling.** Work in an isolated disposable environment without network access, credentials or private files. Set `cli` to the absolute path of the [e3c66f5 release build](https://github.com/blasto333/blasto/tree/e3c66f52b14c6c164cff8fd99ae85c3a8852b25e) with Rust 1.88, Node 24 and the `wasm32-wasip1` target installed. For a fresh run, ask that compiler for one pass on copies. To rerun the saved programs, set `out="$work/replies"` and skip this step.

```bash
for key in baseline short; do
  python3 -B "$b/correct.py" --mixed --suggest --blasto "$cli" \
    --reviewed "$out/write-$key" --out "$out/write-$key-after"
done
```

**Review the copies too.** The following commands execute the reviewed programs, score each input and prepare the helper and loop review.

```bash
for run in "$out"/read-*/; do
  python3 -I "$b/read_score.py" --mixed "$run" > "${run%/}.json"
done
for run in "$out"/write-*/; do
  python3 -I "$b/score.py" --mixed --blasto "$cli" --reviewed "$run" > "${run%/}.json"
done
python3 -B "$b/mixed_summary.py" --plain "$out" --model "$model" --review-template > "$out/review.json"
```

For each task and reply hash in `review.json`, replace `null` with `true` if the answer uses the requested loop or defines and calls the helper with the required name and types. Otherwise enter a short reason in quotes. For the saved records use `smol-review.json`. Compare the report with [our scores](smol-results.json) and keep any differences.

```bash
python3 -B "$b/mixed_summary.py" --plain "$out" --model "$model" \
  --blasto "$cli" --review "$out/review.json" > "$out/report.json"
python3 -B "$b/labels_records.py" --mixed-plain pack "$out" "$out/records.jsonl"
```
