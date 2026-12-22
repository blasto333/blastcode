# Do four examples help a small model write Blasto?

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

A cinema charges $4 for a child’s ticket. We asked a small model what a program prints for an 11-year-old buying two tickets. It guessed `Child` and `88`. A shorter reading guide gave `Child` and `28`. With the same guide and the inputs labeled `age = 11` and `tickets = 2`, it got both lines right.

**Give the model input names for reading. For writing, try [four examples](contexts/cards.txt) and check its code on a copy.** On 32 new programs, the model predicted 11 outputs exactly. On 32 separate writing requests, it solved 16 on the first try and 20 with compiler help. Both skills fell short of the [goal of 26 per skill](../../PLAN.md#development-priorities).

## Reading

Each row uses the same [32 programs](cards-reading.json). Half print one line and half print two.

| Guide and inputs | Words /8 | Choices /8 | Helpers /8 | Loops /8 | Exact /32 | Prompt tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide, in order | 1 | 2 | 1 | 3 | 7 | 84,354 | 154 |
| Reading guide, in order | 2 | 2 | 0 | 2 | 6 | 9,858 | 174 |
| Reading guide, named | 2 | 3 | 3 | 3 | 11 | 9,062 | 155 |
| Same named prompts with text LoRA | 2 | 3 | 2 | 3 | 10 | 9,062 | 160 |

With the same question, switching guides gained `postcard` but lost `photos` and `race`. Switching the request to the [CLI’s named format](../../docs/language/cli.md#ask-what-a-program-prints) gained five and lost none. That format also moves the code above the inputs and ends with `Output:`. The comparison measures those changes together. LoRA lost `concert`. It predicted `false` twice even though one more ticket qualified for the offer. Every reading reply finished.

## Writing

Every request had five [hidden inputs](cards-writing.json). We checked the exact output on Linux and on WebAssembly with WASI. We also checked the argument types, any tests the model wrote and whether it actually used each requested helper.

| First answer | Built /32 | Right types /32 | Inputs /160 | Complete /32 | Cut off | Prompt tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide | 13 | 13 | 60 | 12 | 3 | 84,017 | 2,766 |
| Short guide | 17 | 17 | 75 | 15 | 0 | 21,937 | 1,810 |
| Four examples | 19 | 19 | 80 | 16 | 0 | 13,713 | 1,493 |
| Same examples with text LoRA | 10 | 10 | 40 | 8 | 0 | 13,713 | 1,285 |

The four examples cover a label, two lines, a choice and a helper. The guide also asks for just the program without tests. The public guide led to three replies that repeated tests until the token limit. The four examples used 84% fewer prompt tokens than the public guide. We changed several instructions, so we cannot tell how much the examples alone helped.

The short guide gained four programs and lost `boarding`. Four examples gained `nickname` over the short guide. Adding LoRA lost eight and gained none. All setups missed all eight labels on the first try. Four programs that built with the public guide included tests, as did six with the short guide. All passed their tests. No builds with the four examples included tests.

### One compiler pass on copies

| Setup | Edited / fixed | Built /32 | Right types /32 | Inputs /160 | Labels /8 | Two lines /8 | Decisions /8 | Helpers /8 | Complete /32 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide | 6 / 3 | 19 | 19 | 75 | 0 | 4 | 7 | 4 | 15 |
| Short guide | 6 / 3 | 23 | 23 | 90 | 0 | 5 | 7 | 6 | 18 |
| Four examples | 7 / 4 | 26 | 26 | 104 | 2 | 5 | 7 | 6 | 20 |
| Same examples with text LoRA | 5 / 4 | 15 | 15 | 60 | 1 | 4 | 6 | 1 | 12 |

The compiler suggested edits for 24 failed builds. All 24 copies built. Only 14 passed all checks. An address still read `Lima,Hill Rd` without the requested space. The model also ignored the instruction to look for only lowercase `nut`. The edited program passed four checks and missed `NUT`.

- After one pass, four examples gained `folder`, `nickname` and `track` but lost `parcelnote` compared with the short guide.
- Adding LoRA gained `supper` and lost nine programs, including five helpers. Several answers wrote `pure` where Blasto expects `!pure`. Keep this adapter off by default.
- The [new semicolon suggestion](../../docs/ERROR_HELP.md#missing-semicolon) applied to three new LoRA answers. It rescued `locker` and `supper`. In `boarding`, the program still printed the pier number twice. This result is separate from the [replay on known errors](COMPOSE.md).

## How we checked

- Two independent authors each prepared one set from the language documentation without reading previous study results, training files or tasks. We fixed the guides, setup and target before inspecting the new programs. The selected settings were the reading guide with named inputs and the four examples with one compiler pass, both untuned. No answer or task entered training. Source text after trimming differs from all other programs in the verification set. Skills, topics and patterns can repeat.
- We used Qwen2.5-Coder 1.5B Instruct Q4_K_M and the existing [text adapter](text-adapter.json). One response per task and setup. The baseline used only a [snapshot of llms.txt](contexts/compose-public.txt) and the task. The model received no tools, hidden test inputs or feedback when writing. We kept the same prompts with the adapter on and off. This is one model at one seed. Writing covered four groups and did not test loops.
- Each prediction must match every character with an optional final newline. We reviewed the writing replies before compiling and the changed copies before running them. We removed one enclosing Markdown fence if present. An input passed when both targets exited successfully and printed exactly the expected bytes plus a final newline. The targets agreed on every input’s pass or fail result for programs that built.
- A complete program had to finish, pass all five inputs, take the required types in order and pass its own tests on both targets when present. We [checked 16 unique passing helper answers](cards-review.json) for the requested name, signature, `!pure` and call from `main`. Local parameter names could differ. All met the requirements. A cutoff always counts as a failure. Compiler edits used zero additional model tokens.
- The [full results](cards-results.json) list every gain and loss. Next, test punctuation and capitalization on new tasks. Include loops and another open model before recommending a general change.

## Check the scores offline

Use Python 3.12 from the repository root. This rebuilds the summary from [256 replies and their saved edits](cards-records.jsonl) without a model or executing any reply. It checks the recorded scores and prompts. The archive alone cannot establish model identity or actual execution.

```bash
set -e
b=benchmarks/open-model
work=$(mktemp -d)
python3 -B "$b/test_cards.py"
python3 -B "$b/labels_records.py" --cards unpack "$b/cards-records.jsonl" "$work/replies"
python3 -B "$b/cards_summary.py" "$work/replies" > "$work/report.json"
diff -u "$b/cards-results.json" "$work/report.json"
```

## Repeat with a local model

Use the [pinned weights and llama.cpp b8076](README.md#how-to-repeat-the-run). Start with the untuned model, one slot, 4,096 context tokens, four CPU threads and no GPU. The generator uses seed 42, temperature zero and a budget of 64 answer tokens for reading or 384 for writing. Run in Bash from the repository root.

```bash
set -e
b=benchmarks/open-model
out=$(mktemp -d)
function ask_examples_model() {
  local run="$1" guide="$2"
  shift 2
  python3 -B "$b/generate.py" --cards --model qwen2.5-coder-1.5b-instruct \
    --context "$b/contexts/$guide.txt" --out "$out/$run" "$@"
}
ask_examples_model read-public compose-public --read
ask_examples_model read-guide reading --read
ask_examples_model read-named reading --read --bind
ask_examples_model write-public compose-public
ask_examples_model write-short short-v3
ask_examples_model write-cards cards
```

Restart with the same settings and `--lora` pointing to the [text adapter](EXPERIMENTS.md#how-we-tested-lora). Verify its SHA-256. In the same shell run `ask_examples_model read-adapter reading --read --bind` and `ask_examples_model write-adapter cards`. Stop the server.

**Review every writing reply before checking the copies.** Use an isolated disposable machine without credentials, network or private files. Set `cli` to the absolute path of the [compiler build](https://github.com/blastoinc/blasto/tree/826384fcf60966af79ad8ceeb912f0ca948a3a73) with Rust 1.88, WASI and Node 24. To replay saved replies instead, set `out="$work/replies"` and skip creating copies.

```bash
python3 -I "$b/verify_data.py" --cards --blasto "$cli"
for key in public short cards adapter; do
  python3 -B "$b/correct.py" --cards --suggest --blasto "$cli" \
    --reviewed "$out/write-$key" --out "$out/write-$key-after"
done
```

**Review the edited copies too.** These commands execute the reviewed programs.

```bash
for run in "$out"/read-*/; do
  python3 -I "$b/read_score.py" --cards "$run" > "${run%/}.json"
done
for run in "$out"/write-*/; do
  python3 -I "$b/score.py" --cards --blasto "$cli" --reviewed "$run" > "${run%/}.json"
done
python3 -B "$b/cards_summary.py" "$out" --review-template > "$out/reviews.json"
```

Match each task and answer hash to its program. In `reviews.json` replace each `null` with `true` if the helper meets the requirements or a short reason in quotes if it fails. When replaying identical replies, run `cp "$b/cards-review.json" "$out/reviews.json"` to use the saved decisions. Report any differences.

```bash
python3 -B "$b/cards_summary.py" "$out" --blasto "$cli" --reviews "$out/reviews.json" > "$out/report.json"
diff -u "$b/cards-results.json" "$out/report.json"
```
