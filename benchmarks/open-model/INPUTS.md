# Does showing the first line help?

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

A podcast lasts 150 seconds. We asked for a program that takes the time first and the show name second. Qwen wrote the right calculation but swapped the two inputs. We tried the same request with one extra instruction.

> Start main with this line:
>
> `fn main(seconds: u32, show: str) {`

This time Qwen put the inputs in order. With `150` and `Morning News` the program printed `Morning News 2`. It passed all five checks.

## Results on 16 new requests

Both versions asked for a whole program. Both used the [same short guide](contexts/short-v3.txt) and spelled out every input name, type and position. The extra line came only from those details. No other changes to the task, guide or language.

| Local model | Opening line shown | Built /16 | Built with right types /16 | Inputs passed /80 | Complete /16 | Input tokens | Answer tokens |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SmolLM2 | No | 8 | 5 | 9 | 1 | 12,052 | 1,033 |
| SmolLM2 | Yes | 11 | 11 | 19 | 2 | 12,437 | 826 |
| Qwen2.5-Coder | No | 11 | 10 | 31 | 6 | 11,069 | 951 |
| Qwen2.5-Coder | Yes | 11 | 11 | 40 | 8 | 11,409 | 906 |

- SmolLM2 gained the quilt and countdown programs. It lost the scarf comparison. Three of its earlier builds stopped compiling.
- Qwen gained the podcast and reading log without losing any programs. It included tests in four builds without the opening line and three with it. Those tests all passed. SmolLM2 included no tests in programs that built.
- Both models used fewer answer tokens with the opening line. The extra prompt tokens outweighed those savings for both models. All replies finished within budget.
- **Neither model solved any of the four text requests.** A postcard without its exclamation mark still fails. Test punctuation, line breaks and spaces separately from argument order. [See what happened with a dedicated text guide](COMPOSE.md).

Try including the first line if an agent mixes up inputs. The sample is small, so keep it optional. This writing study measures one prompt change. It tells us little about reading or a different language syntax. The [earlier study](SMOL.md) covers reading and the public `llms.txt` baseline.

## How we checked

An independent author prepared [16 requests](header-writing.json), four each for text, decisions, helpers and loops, without seeing earlier prompts, scores or tasks. The protocol and both prompt forms were fixed before seeing the new answers. All 80 reference cases passed on native Linux and WASI. Topics can repeat. We checked for duplicate program text against training and earlier reference programs. Keep these tasks, cases and replies out of training.

Each model got one try per request per setup. We reviewed the code first. To pass an input, both targets had to exit successfully and print the exact output with a final newline. Their pass/fail decisions agreed. Complete programs also needed all five inputs, a finished answer, the right `main` types in order, passing tests if present and any requested helper or loop. Local variable names could vary. [Eight source reviews](header-review.json) checked helper definitions, calls and actual loop use. No compiler edits, hints from test cases, retries, training or tools during generation. [Full results](header-results.json) include all gains, losses and token counts.

### A separate check on a known error

Both Qwen answers for `quilting` used `return` before the final name. The [development compiler](../../docs/ERROR_HELP.md#finish-a-helper) can now suggest a change on a copy. The answer with the opening line then passed all five cases and its own test. The other answer still added the extra squares twice, passing only one case and failing its own test. We kept both original failures in the table. This replay helped design the suggestion. Test it on new programs before claiming a gain.

## Check the records offline

From the repository root with Python 3.12, rebuild the report from the [64 replies](header-records.jsonl). These checks validate prompts, hashes, decisions and recorded scores without executing replies. They cannot prove the model identity or the recorded execution independently.

```bash
set -e
b=benchmarks/open-model
python3 -B "$b/test_labels.py"
out=$(mktemp -d)
python3 -B "$b/labels_records.py" --inputs unpack "$b/header-records.jsonl" "$out/replies"
python3 -B "$b/mixed_summary.py" --inputs "$out/replies" > "$out/report.json"
diff -u "$b/header-results.json" "$out/report.json"
```

## Repeat the trial

Use the pinned [SmolLM2](SMOL.md#repeat-with-a-local-model) and [Qwen](README.md#how-to-repeat-the-run) weights with llama.cpp b8076, four CPU threads, one slot, 4,096 context tokens and no adapter. Both use Q4_K_M. Run one local server at a time on port 18437. The generator uses temperature zero, seed 42 and a 384-token answer limit. In Bash from the repository root, start with SmolLM2 running.

```bash
set -e
b=benchmarks/open-model
out=$(mktemp -d)
function compare_opening_line() {
  local key="$1" model="$2"
  python3 -B "$b/generate.py" --inputs --model "$model" \
    --context "$b/contexts/short-v3.txt" --out "$out/$key-base"
  python3 -B "$b/generate.py" --inputs --header --model "$model" \
    --context "$b/contexts/short-v3.txt" --out "$out/$key-header"
}
compare_opening_line smol smollm2-1.7b-instruct
```

Switch the server to Qwen, then run `compare_opening_line qwen qwen2.5-coder-1.5b-instruct` in the same shell. Stop the server.

**Review every program before running it.** Use an isolated disposable machine with no private files, credentials or network. Set `cli` to the absolute path of the [e3c66f5 build](https://github.com/blastoinc/blasto/tree/e3c66f52b14c6c164cff8fd99ae85c3a8852b25e) with Rust 1.88, the WASI target and Node 24 installed. These commands execute reviewed replies and collect answers needing manual checks.

```bash
for run in smol-base smol-header qwen-base qwen-header; do
  python3 -I "$b/score.py" --inputs --blasto "$cli" --reviewed "$out/$run" > "$out/$run.json"
done
python3 -B "$b/mixed_summary.py" --inputs "$out" --review-template > "$out/review.json"
```

For each task and answer hash in `review.json`, replace `null` with `true` if the helper has the requested name and types and is called correctly, or the loop performs the requested work. Otherwise give a short reason in quotes. Report differences from the saved results.

```bash
python3 -B "$b/mixed_summary.py" --inputs "$out" --review "$out/review.json" > "$out/report.json"
python3 -B "$b/labels_records.py" --inputs pack "$out" "$out/records.jsonl"
```
