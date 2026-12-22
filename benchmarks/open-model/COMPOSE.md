# Can a small model put two pieces of text together?

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blasto333/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

A ferry sign should read `SANDY BAY at 9 AM`. The name arrives with extra spaces. The program needs to clean it up, put the name in capital letters and leave the time alone.

With the public guide, Qwen wrote `port.trim().to_uppercase()`. That failed to build. With the text guide and the earlier text LoRA, it wrote `text.upper(text.trim(port))`. All five ferry signs came out right.

**Start with the [text guide](contexts/text-v2.txt) for text work.** If you try the adapter, check your line breaks too. It gained three programs and lost one. A flower card that should have put the message below the name printed everything on one line.

## Writing

Each program got five inputs. We checked the exact output on native Linux and WebAssembly with WASI. A row in the table covers 16 tasks. No compiler edits were used in these scores.

| Setup | Built | Right types | Inputs /80 | Complete /16 | Input tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide | 4 | 4 | 5 | 1 | 41,915 | 579 |
| Short guide | 3 | 3 | 15 | 3 | 10,875 | 593 |
| Text guide | 5 | 5 | 25 | 5 | 8,235 | 521 |
| Same text guide with text LoRA | 9 | 9 | 36 | 7 | 8,235 | 446 |

The short guide gained two working programs even though one fewer built. The text guide gained two more. Adding LoRA helped `ferrysign`, `radiocall` and `bakerylist` but lost `flowercard`. It handled all four tasks about joining pieces of text and **none of the four tasks about printing two lines**. The [results](compose-results.json) list every gain, loss and group.

## Reading

We also checked the same adapter on a separate set of 16 programs. Each setup got eight one-line and eight two-line answers to predict. An optional final newline was allowed.

| Setup | Words /4 | Choices /4 | Helpers /4 | Loops /4 | Exact /16 | Input tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide and inputs in order | 0 | 2 | 2 | 2 | 6 | 42,022 | 102 |
| Reading guide and named inputs | 2 | 2 | 3 | 4 | 11 | 4,382 | 119 |
| Same named prompts with text LoRA | 2 | 2 | 3 | 4 | 11 | 4,382 | 87 |

The reading guide with named inputs gained five predictions and lost none. That changed two things at once. Adding LoRA to these prompts left exactly the same 11 answers correct. Its effect varied on [earlier tasks](EXPERIMENTS.md#text-adapter) and [everyday programs](MIXED.md). Leave it off by default. Run trusted programs to check the output.

## What we measured

- An independent author prepared the [writing requests](compose-writing.json) and [reading programs](compose-reading.json). All 96 reference inputs passed on both targets. We checked for duplicate source text across the benchmark and training files. Concepts and combinations of familiar calls can overlap. Keep these tasks and their answers out of training.
- We used Qwen2.5-Coder 1.5B Instruct Q4_K_M and the [frozen text adapter](text-adapter.json). We chose setups before inspecting replies. The baseline got a [snapshot of the public llms.txt](contexts/compose-public.txt) and the request alone. Each setup got one independent reply, no tools, retries, hidden cases or compiler feedback. Every reply finished. This is one model, one seed and a small sample.
- We [reviewed the replies](compose-records.jsonl) before running the writing answers. A build required both targets. The input types had to match in order. A passing input required the correct printed bytes with a final newline and a successful exit on both targets. They agreed on every pass or failure. A complete program needed all five passes, the right types, a finished answer and passing tests if present. No tasks required a helper or a loop. No program that built included tests.

### A separate replay on six known mistakes

Six replies put two `print` calls on separate lines without a semicolon. On these six, the [previous compiler](https://github.com/blasto333/blasto/tree/e6bd68ede37672dd75f16d9b66e050c8d1e3e4c9) gave no edits. The [development preview](../../docs/ERROR_HELP.md#missing-semicolon) suggested checked copies for five, including some that needed a text function too. Each passed all five cases on both targets. The remaining answer used an unsupported `to_lowercase` method. The compiler withheld that edit. These examples motivated the change. They do not count as new evidence that it generalizes.

We then [checked the same compiler on new requests](CARDS.md). That study includes eight new programs that print two lines.

## Check the evidence offline

The following commands rebuild the report using Python 3.12 from the repository root. They check the saved prompts and scores without calling a model or executing replies. The archive cannot independently prove the identity of the model or the execution results.

```bash
set -e
b=benchmarks/open-model
work=$(mktemp -d)
python3 -B "$b/test_labels.py"
python3 -B "$b/labels_records.py" --compose unpack "$b/compose-records.jsonl" "$work/replies"
python3 -B "$b/compose_summary.py" "$work/replies" > "$work/summary.json"
diff -u "$b/compose-results.json" "$work/summary.json"
```

## Repeat locally

Start the [pinned server and model](README.md#how-to-repeat-the-run) without LoRA. Use llama.cpp b8076, four CPU threads, a 4,096-token context, one slot and no GPU. The generator uses seed 42, temperature zero, 64 answer tokens for reading and 384 for writing. Run the following in Bash from the repository root.

```bash
set -e
b=benchmarks/open-model
out=$(mktemp -d)
function ask_text_model() {
  local run="$1" guide="$2"
  shift 2
  python3 -B "$b/generate.py" --compose --model qwen2.5-coder-1.5b-instruct \
    --context "$b/contexts/$guide.txt" --out "$out/$run" "$@"
}
ask_text_model read-public compose-public --read
ask_text_model read-named reading --read --bind
ask_text_model write-public compose-public
ask_text_model write-short short-v3
ask_text_model write-text text-v2
```

Restart the same server with `--lora` pointing to the [text adapter](EXPERIMENTS.md#how-we-tested-lora). Check its SHA-256 against [the original record](text-adapter.json). Use the same shell.

```bash
ask_text_model read-adapter reading --read --bind
ask_text_model write-adapter text-v2
```

Stop the server. **Review every writing reply before running it.** Use an isolated disposable environment without private files, network or credentials. Set `cli` to the absolute path of the [e3c66f5 build](https://github.com/blasto333/blasto/tree/e3c66f52b14c6c164cff8fd99ae85c3a8852b25e) with Rust 1.88, the WASI target and Node 24 installed. To repeat the checks on the saved programs, set `out="$work/replies"`. Record any differences.

```bash
for arm in public named adapter; do
  python3 -I "$b/read_score.py" --compose "$out/read-$arm" > "$out/read-$arm.json"
done
for arm in public short text adapter; do
  python3 -I "$b/score.py" --compose --blasto "$cli" --reviewed "$out/write-$arm" > "$out/write-$arm.json"
done
python3 -B "$b/compose_summary.py" "$out" --blasto "$cli" > "$out/report.json"
python3 -B "$b/labels_records.py" --compose pack "$out" "$out/records.jsonl"
diff -u "$b/compose-results.json" "$out/report.json"
```
