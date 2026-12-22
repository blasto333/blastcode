# Can a small model read a sign and write a program?

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

A sign should say `WEST exit`. Qwen guessed `WEST EXIT` with the public guide and just `EXIT` with the reading guide. We checked spaces, capitalization and every line exactly.

**For now, give Qwen the input names and the reading guide. For writing, give it [four examples](contexts/cards.txt) and test the result.** On these 32 new writing requests the four examples used 84% fewer prompt tokens than the public guide. They led to 22 complete programs on the first try and 23 with one compiler pass. The public guide gave 16 and 19.

[See the repeat on 64 new tasks](REPEAT.md). The same reading adapter helped again with identical prompts. The writing guides tied on the first try this time.

## Reading

We asked Qwen to predict [32 outputs](focus-reading.json) without running the code. Each group has eight questions. The last two rows use identical messages. Only the adapter changes.

| Guide and input format | Words | Choices | Helpers | Loops | Exact /32 | Prompt tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Public guide](contexts/compose-public.txt), in order | 0 | 1 | 4 | 2 | 7 | 84,033 | 214 |
| [Reading guide](contexts/reading.txt), named | 3 | 7 | 5 | 4 | 19 | 8,733 | 154 |
| [Short instructions](contexts/focus.txt), named | 2 | 4 | 4 | 2 | 12 | 3,549 | 184 |
| Same short instructions with reading LoRA | 3 | 5 | 4 | 3 | 15 | 3,549 | 196 |

The public comparison changes the guide and the question format together. The [previous experiment](CARDS.md) separated them. The shortest prompt got the sign right but lost seven correct predictions overall compared with the reading guide.

Training a small add-on called LoRA gave six new correct answers but lost three, including the sign. The tuned model put `WEST` and `exit` on separate lines. On these programs, the untuned model with the reading guide still did better. Keep this adapter experimental.

## Writing

Each [writing request](focus-writing.json) had five hidden input cases. A case counts once if the output matched on **both** native Linux and WebAssembly with WASI. Each row shows the first answer, then the same answer with at most one compiler pass. The second step uses zero extra model tokens.

| Guide | Built /32 | Right types /32 | Inputs /160 | All outputs /32 | Complete /32 | Prompt tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide | 20 → 25 | 20 → 25 | 85 → 100 | 17 → 20 | 16 → 19 | 83,936 | 1,871 |
| Four examples | 25 → 27 | 25 → 27 | 110 → 120 | 22 → 24 | 22 → 23 | 13,632 | 1,370 |
| [Revised examples](contexts/focus-write.txt) | 24 → 26 | 24 → 26 | 110 → 120 | 22 → 24 | 21 → 22 | 13,152 | 1,317 |

A complete answer must finish, pass every case, accept the requested types in order, pass any tests it included and use the required helper correctly. We reviewed [nine distinct helper answers](focus-review.json). In two replies for `attic` the output looked right, but `main` printed the label directly and skipped the required helper. Both failed. One public answer failed its own test. All writing runs used the untuned model.

| After one pass | Edited / rescued | Labels /8 | Two lines /8 | Decisions /8 | Helpers /8 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Public guide | 5 / 3 | 4 | 4 | 8 | 3 |
| Four examples | 2 / 1 | 6 | 7 | 8 | 2 |
| Revised examples | 2 / 1 | 7 | 7 | 6 | 2 |

- All nine edited copies built. Only five became complete. No passing answer needed edits.
- After correction, the four examples gained eight tasks and lost four compared with the public guide. They solved one fewer helper. The revised examples gained four tasks but lost five compared with the original four. They changed wording and examples together, so this comparison cannot isolate the effect of type annotations.
- Keep the existing examples available with `target/release/blasto doc --agent=examples` in the source preview. Try unfamiliar tasks with loops and helpers before changing the default. See [individual gains and losses](focus-results.json).

## What we measured

Two authors prepared separate reading and writing evaluations. Three other authors prepared [192 training programs](focus-train.json), each with three inputs. We used 48 patterns with four variations each. The resulting 576 training pairs share language features. They are not 576 independent programs. We removed exact source overlaps before training and verified all 768 reference cases on both targets. The checks cannot rule out similar logic expressed in different words.

We pinned the tasks, guides, training code and prompt generator before generation. The baseline used only the [public guide as of #75](contexts/compose-public.txt) and the task. We used Qwen2.5-Coder-1.5B-Instruct Q4_K_M, llama.cpp b8076, one CPU slot, four threads, 4,096 context tokens, temperature 0, seed 42 and one answer per task and configuration. The limits were 64 answer tokens for reading and 384 for writing. Reading permits one optional final newline. We reviewed all 96 writing replies and nine changed copies before executing them. All six writing score files and all suggested copies matched when checked again with [the reviewed compiler](https://github.com/blastoinc/blasto/commit/3dc667b3c822b739bb5e9be66f89d56e533d94a6).

This is one model and a small sample. The [earlier round](CARDS.md) used different tasks. Compare configurations within each round. The goal is at least 26 out of 32 on each skill, repeated on fresh programs.

## Audit the saved answers offline

From the repository root with Python 3.12, check [224 replies and the saved edits](focus-records.jsonl) without running a model or any generated program. This reconstructs the prompts, corrections and scores. The audit checks the saved execution records. It relies on the recorded run labels for adapter identity. It cannot prove which weights were loaded or repeat a compiler run by itself.

```bash
set -e
b=benchmarks/open-model
work=$(mktemp -d)
python3 -B "$b/test_focus.py"
python3 -B "$b/labels_records.py" --focus unpack "$b/focus-records.jsonl" "$work/replies"
python3 -B "$b/cards_summary.py" --focus "$work/replies" > "$work/report.json"
diff -u "$b/focus-results.json" "$work/report.json"
```

## Train and repeat locally

Follow the [pinned training setup](EXPERIMENTS.md#how-we-tested-lora) for the full checkpoint in `base` and the [inference setup](README.md#how-to-repeat-the-run) for the smaller Q4_K_M file. Use a source build with the compiler changes in [#77](https://github.com/blastoinc/blasto/pull/77). Review the reference programs before running them. Keep the experiment on a disposable machine without private data, credentials or external network access.

```bash
set -e
b=benchmarks/open-model
cli="$PWD/target/release/blasto"
out=$(mktemp -d)
python3 -I "$b/verify_data.py" --focus --blasto "$cli"
HF_HUB_OFFLINE=1 python3 -B "$b/train.py" --focus base "$out/adapter"
python3 -B "$b/export.py" "$out/adapter" "$out/focus.gguf"
sha256sum "$out/focus.gguf"
```

We used rank 8, alpha 16, no dropout, and 311,296 trainable parameters in the last eight layers. AdamW used a learning rate of 0.0002, zero weight decay and batches of four for one pass. We grouped similar lengths before shuffling batches and calculated loss on answer tokens only. Different hardware may produce different weights.

The exported adapter in this run had SHA-256 `8a2b5b0da084ee00e8e2c3d08f5c36e40c04c4186b265e7a3f4d16ee564b07b5`.

Start the local server on `127.0.0.1:18437` with the untuned model. Use a Bash shell for these commands.

```bash
function ask_blasto_trial() {
  local run="$1" guide="$2"
  shift 2
  python3 -I "$b/generate.py" --focus --model qwen2.5-coder-1.5b-instruct \
    --context "$b/contexts/$guide.txt" --out "$out/$run" "$@"
}
ask_blasto_trial read-public compose-public --read
ask_blasto_trial read-named reading --read --bind
ask_blasto_trial read-focus focus --read --bind
ask_blasto_trial write-public compose-public
ask_blasto_trial write-cards cards
ask_blasto_trial write-focus focus-write
```

Restart with the same settings plus `--lora "$out/focus.gguf"`. Run `ask_blasto_trial read-adapter focus --read --bind`. Stop the server.

**Inspect every writing reply before checking its source.** The compiler suggests changes only on a copy.

```bash
for key in public cards focus; do
  python3 -B "$b/correct.py" --focus --suggest --blasto "$cli" \
    --reviewed "$out/write-$key" --out "$out/write-$key-after"
done
```

**Review the changed copies too.** Scoring runs those programs.

```bash
for run in "$out"/read-*/; do
  python3 -I "$b/read_score.py" --focus "$run" > "${run%/}.json"
done
for run in "$out"/write-*/; do
  python3 -I "$b/score.py" --focus --blasto "$cli" --reviewed "$run" > "${run%/}.json"
done
python3 -B "$b/cards_summary.py" --focus "$out" --review-template > "$out/reviews.json"
```

For each task and answer hash, replace `null` with `true` if the helper signature and call meet the request, or a short reason in quotes for rejection. Only reuse [saved decisions](focus-review.json) for identical replies. Compare the full results, including regressions.

```bash
python3 -B "$b/cards_summary.py" --focus "$out" --blasto "$cli" \
  --reviews "$out/reviews.json" > "$out/report.json"
diff -u "$b/focus-results.json" "$out/report.json"
```
