# Show the model where the space goes

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

Want `Cabin OAK`? Give the model the [text guide](contexts/text-v2.txt), then ask “Give main a cabin (str). Print one line with `"Cabin "`, then the cabin in uppercase.” The space before the closing quote matters.

On the same 16 requests, the untuned model solved **3** when we described the space separately and **8** when we put it inside the quotes. One round of compiler suggestions on copies gave **4** and **13**. A later compiler change fixed two more known mistakes. We need fresh programs to see whether that change generalizes.

## What we changed

We compared `"Cabin", one space, then` with `"Cabin ", then`. Both prompts quote the label. The second is shorter. The wording about spaces and the prompt length changed together. The [requests](spacing-writing.json) put a label before a value, after it, between two values or on either side. Each placement has one task each for uppercase, lowercase, trimming and replacing underscores. The author knew missing spaces caused failures in [the previous study](LABELS.md). This is a focused follow-up on formatting.

We used Qwen2.5-Coder-1.5B-Instruct Q4_K_M, llama.cpp b8076, four CPU threads, one slot, 4,096 context tokens, temperature zero, seed 42 and a 384-token answer limit. Each prompt included only the unchanged text guide and the request. Each had one first answer. We also tried the same prompts with the previous [text LoRA](EXPERIMENTS.md#text-adapter). Keep these exercises out of training.

## First answers

| Model and request | Built /16 | Inputs /80 | Complete /16 | Input tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: |
| Untuned, separate | 5 | 15 | 3 | 7,995 | 435 |
| Untuned, inside quotes | 9 | 40 | 8 | 7,921 | 442 |
| LoRA, separate | 8 | 20 | 4 | 7,995 | 369 |
| LoRA, inside quotes | 9 | 40 | 8 | 7,921 | 715 |

The untuned model gained `campsite`, `concession`, `farmstand`, `seedling` and `takeout` with no losses. LoRA gained four from moving the spaces. The two models tied on the total with spaces inside quotes but solved different tasks. LoRA gained `attic` and `lostfound` and lost `campsite` and `takeout`. Its `bakerycase` answer hit the token limit and counts as a failure.

We reviewed the answers before compiling them. We removed one optional outer code fence. Each of five hidden inputs has to produce the exact output on Linux and WebAssembly with WASI, including all spaces and the final newline. Empty strings and repeated spaces count. A complete program must also declare the requested argument types in order and pass its own tests. All 80 reference inputs passed on both targets. The targets agreed on the pass or fail status of every input we could run.

## What one compiler pass added

We started each compiler from the same first answer. We reviewed the proposed copies and scored them with no further model calls. Neither compiler saw the expected answers or changed the original program.

| Request | [Compiler from #65](https://github.com/blastoinc/blasto/tree/1f89d074e9b214efa2f035c25b01939b9a8816fa) built · inputs · complete | Later preview built · inputs · complete |
| --- | --- | --- |
| Untuned, separate | 12 · 20 · 4 | 13 · 20 · 4 |
| Untuned, inside quotes | 14 · 65 · 13 | 16 · 75 · 15 |
| LoRA, separate | 14 · 20 · 4 | 14 · 20 · 4 |
| LoRA, inside quotes | 13 · 60 · 12 | 13 · 60 · 12 |

With the original compiler, moving spaces into the quoted labels improved the untuned results from 0 to 4 before the value, 2 to 3 after it, 1 to 3 between two values and 0 to 3 for labels on both sides. Each group has only four requests. Keep LoRA optional. With these quoted labels and compiler edits it lost `gallery` compared with the untuned model.

**We designed the preview edit after seeing the answers.** Two replies used `name.replace('_', ' ')`. The preview can suggest `text.replace(name, "_", " ")`. On copies of the untuned answers with spaces in quotes, that solved `bakerycase` and `showtime`. In the separate-space run `showtime` compiled but still missed spaces. In `scrimmage` the model dropped the word `Go`. No compiler edit could infer the missing word from the valid code. These scores describe one narrow task family and do not establish the [broader target](../../PLAN.md#development-priorities).

## Check the evidence offline

The [records](spacing-records.jsonl) contain 64 first replies with the changes to each copy. The [summary](spacing-results.json) includes each gain and loss, file hashes, groups and tokens. Count tokens only on the first answers. The checks below reconstruct the data and verify consistency. They never execute model code or prove where replies came from.

```bash
b=benchmarks/open-model
python3 -B "$b/test_labels.py"
work=$(mktemp -d)
python3 -B "$b/labels_records.py" --spacing unpack "$b/spacing-records.jsonl" "$work/saved"
python3 -B "$b/spacing_summary.py" "$work/saved" > "$work/report.json"
diff -u "$b/spacing-results.json" "$work/report.json"
```

## Repeat the experiment

Follow the [local setup](README.md#how-to-repeat-the-run). Use Bash from the repository root. Start the untuned server, then run these commands.

```bash
set -e
b=benchmarks/open-model
out=$(mktemp -d)
function ask_spacing_model() {
  local name="$1"
  shift
  python3 -B "$b/generate.py" --spacing --model qwen2.5-coder-1.5b-instruct \
    --context "$b/contexts/text-v2.txt" --out "$out/$name" "$@"
}
ask_spacing_model separate
ask_spacing_model literal --literal
```

Stop the server. Restart with the same settings and `--lora` pointing to the [verified text adapter](text-adapter.json). Confirm its SHA-256 against `adapter_gguf_sha256`. Run `ask_spacing_model separate-adapter` and `ask_spacing_model literal-adapter --literal`. Stop the server.

**Read every reply before using the compiler.** Use a disposable offline machine without private files or credentials. Set `old` to a separate build at `1f89d07` and `cli` to the preview build. For saved answers, use `out="$work/saved"` and skip creating the copies.

```bash
for key in separate literal separate-adapter literal-adapter; do
  python3 -B "$b/correct.py" --spacing --blasto "$old" --suggest --reviewed "$out/$key" --out "$out/$key-after"
  python3 -B "$b/correct.py" --spacing --blasto "$cli" --suggest --reviewed "$out/$key" --out "$out/$key-preview"
done
```

**Review the copies too.** The following commands execute the reviewed programs. Compare the new results with the saved ones and report differences.

```bash
for run in "$out"/*/; do
  python3 -I "$b/score.py" --spacing --blasto "$cli" --reviewed "$run" > "${run%/}.json"
done
python3 -B "$b/spacing_summary.py" "$out" > "$out/report.json"
diff -u "$b/spacing-results.json" "$out/report.json"
```
