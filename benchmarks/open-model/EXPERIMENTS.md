# Help a small model read and write Blasto

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

**Give the model a short writing guide. When asking it to read code, label the inputs. Run trusted code to check the answer.** Our [text adapter](#text-adapter) improved writing on a small set of text requests but made reading worse. Keep LoRA adapters experimental.

Try `target/release/blasto doc --agent` in the development checkout after 0.4.0. It prints the [current guide](../../src/agent/short.txt) offline. The first writing comparison used the [original short guide](contexts/short.txt). [The original study](README.md) explains the model, compiler and isolated environment. [The follow-up results](followup.json) list the successful task IDs and token counts.

[Six local models](compact/) tried the same eight reading questions and eight writing requests. The earlier reading adapter lost one answer and gained one working program. [Run a manual comparison](compact/ACTIONS.md) with the same guides.

[A larger reading experiment](FOCUS.md) trained on 576 verified examples and tested on 32 separate programs. With the same short instructions the adapter gained six answers and lost three. A fuller guide with the plain model did better. On [32 more programs](REPEAT.md) the same adapter gained four answers and lost one. This time it beat the fuller guide by two.

[Four short examples](CARDS.md) checks a new writing guide on labels, line breaks, decisions and helpers. A separate reading comparison checks what changes when we name the inputs.

[Two pieces of text](COMPOSE.md) compares the latest public guide, short guides and text LoRA on 16 new writing requests and 16 separate reading programs. The adapter gained three programs, lost one and left the same 11 predictions correct.

[The first line of main](INPUTS.md) compares the same requests with and without a typed opening line on 16 new tasks.

[A second model](SMOL.md) checks how well the same guides work for SmolLM2. See how often it used the requested types, what the compiler fixed and how to compare another model without training.

[Everyday programs](MIXED.md) combines words, decisions, helpers and loops with a single short guide per skill. It compares named inputs, compiler help and LoRA with the public baseline.

[Spaces in labels](SPACING.md) tests whether a model does better when it can see the exact space between a label and a value. Compare the original requests, one compiler pass and a later edit designed for two known mistakes.

[Labels and decisions](LABELS.md) compares the public guide, a short guide, quoted output words, one compiler pass and the same text adapter on new requests. It includes a way to check the saved results locally without a model.

[Printing a label and a number](PRINT.md) compares 24 new writing requests and checks for regressions on the prior text tasks. The latest `doc --agent=text` uses the [updated guide](contexts/text-v2.txt). Keep the older files for the studies below.

[A follow-up with 64 new tasks](PAIRED.md) compares the published `llms.txt` with shorter guides, the named-input format and one compiler correction. It includes the command for preparing reading questions locally.

## Reuse training programs

[Export the saved pool](training-v2/) or request new practice programs from a larger model. Keep model comparisons and their answers outside the training files. The historical runs below keep their original inputs.

## Writing

We asked the same Qwen2.5-Coder-1.5B-Instruct model for one complete program per task. These [16 new tasks](fresh-writing.json) have 73 input cases. We froze the two writing guides before measuring this set.

| First answer | Compiled | All outputs right | Also passed generated tests | Prompt tokens |
| --- | ---: | ---: | ---: | ---: |
| [Previous llms.txt](contexts/updated.txt) | 5/16 | 2/16 | 2/16 | 36,742 |
| [Short guide](contexts/short.txt) | 8/16 | 6/16 | 5/16 | 10,694 |

The short guide used 71% fewer input tokens in this run. It passed 32 of 73 individual cases, compared with 10. Each input counts once and must pass on both targets. The model got one film calculation right but wrote a failing test for it. An agent should flag that disagreement before changing either the code or the test.

We checked the order and types of `main` arguments using `doc --json`. We also inspected every output-passing program for required helper signatures, calls and loops. Both required helpers were present and called. No loop task passed all outputs. The scorer checks declared helper names. A reviewer still needs to check actual use and loop requirements.

On the [earlier eight tasks](holdout.json) the short guide and the previous guide each got four outputs right. The shorter version also used the requested temperature type. With our mixed LoRA on the previous guide only two compiled. Only the temperature task passed all outputs, and it still used the wrong type. All four [harder tasks](probes.json) failed with and without that adapter.

## One chance to correct a compile error

We took the eight short-guide programs that failed compilation. We sent each first error, its position and any compiler hint to the original untuned model. We used the [new diagnostics](https://github.com/blastoinc/blasto/commit/00697ed35c797174676ed30cfb94547d46087317). The model saw no expected outputs. With the rejected answer in its history, it repeated all eight replies exactly. In a separate trial without the failed answer it changed six. **Neither approach rescued a program.** Each trial starts from the same eight failures. Programs that compiled on the first attempt are carried forward untouched.

The first retry used 6,470 extra prompt tokens and 564 answer tokens. Starting fresh used 5,866 and 512. We then tried compiler suggestions without a second model request.

## Compiler suggestions

A model wrote `distance += 250;`. Blasto suggested `distance = distance + 250;`. It checked the types on a copy. We reviewed the copy and ran it on the same inputs. No tests or model weights changed.

On the original 16 short-guide answers, the compiler suggested changes to four of eight rejected files. All four then passed every input. The overall count went from 32 to 50 of 73 individual cases and from 6 to 10 complete sets of outputs. We rejected the bin counter because it used four separate checks despite the request for a list and loop. The film program still failed its own test. **Five complete solutions became eight.** The three additions were `filecheck`, `markers` and `itinerary`. These examples informed the rules, so this replay measures how the rules work on known mistakes.

A separate author wrote [32 new tasks](blind-writing.json) after we fixed the rules and guides. Each group of eight covers one area, in order, arithmetic, decisions, text and working with several values. Only the task text went to the model. We checked all 179 cases for the reference answers on native Linux and WASI. The score counts a complete task only if the answer builds on both targets, gives every expected output, takes the requested argument types in order and passes any inline tests it includes. These tasks allow any implementation.

| Guide | Compiled before / after | Individual cases before / after | Complete tasks before / after | Prompt tokens |
| --- | ---: | ---: | ---: | ---: |
| Previous | 13 / 14 | 56 / 61 | 8 / 9 | 73,744 |
| Short | 16 / 17 | 65 / 68 | 8 / 8 | 21,648 |
| Short plus library examples | 15 / 17 | 64 / 68 | 9 / 9 | 30,768 |

Each pair shows the first answer and the score after one local suggestion pass. See [task IDs, token counts and input hashes](compiler-trial.json). The last row is exploratory. After seeing the first two runs, we appended [one example for each built-in](contexts/short-builtins.txt) to the short guide. It helped on `shelf`, where both identical titles must print. All three prompts missed every task in the text group. A catalog alone was little help. The next experiment should test smaller examples focused on the requested operation, with new independent tasks.

The previous guide produced eight complete solutions with 73,744 prompt tokens. The short guide used 21,648, about 71% fewer. It solved `signal` and missed `score`, which the previous guide got right. With the previous guide, the ferry code used division and a remainder. The compiler corrected the increment, raising its complete solution count to nine.

The short guide gave 16 programs that compiled and eight complete solutions. The compiler edits brought the compile count to 17. The ferry program then passed three more inputs, but subtracting the full capacity on a partially loaded trip can make an unsigned count go below zero. It still failed the task. Keep the original test cases and look at the outputs even after a successful check.

## Inclusive range replay

We saw `1..=n` in saved replies, then added [inclusive ranges](../../docs/language/syntax.md#include-the-last-number) to the compiler. We rescored the same 96 first answers without changing their text or asking the model again. These are development results on known mistakes. They do not measure the updated guide or predict performance on unseen tasks.

| Frozen guide | First answers before / after | With compiler suggestions before / after |
| --- | ---: | ---: |
| Previous | 8 / 9 | 9 / 12 |
| Short | 8 / 11 | 8 / 11 |
| Short with library examples | 9 / 12 | 9 / 12 |

Each score counts complete tasks out of 32. All three prompts gained `squares`. The short prompts also gained `stamps` and `payments` directly. The previous guide needed the suggested assignment changes for those two. No previously passing task failed. To repeat the comparison, keep the replies unchanged and run the compiler trial with the build from [PR 59](https://github.com/blastoinc/blasto/pull/59) and then with inclusive ranges. Use different output directories.

## Working with text

After seeing text tasks fail, we compared the [general guide](contexts/short-v2.txt) with [six text examples](contexts/text.txt) on [16 new tasks](text-writing.json). A separate author wrote these tasks without seeing the guides or previous benchmarks. We froze both prompts before viewing the questions. We used the same untuned model, user instruction, seed, temperature, token limit and compiler. Only the guide changed. No corrections or retries. We checked 80 inputs on native Linux and WASI.

| First answers | Compiled | Correct inputs | Complete programs | Prompt tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: |
| General | 2/16 | 6/80 | 1/16 | 10,603 | 678 |
| Text | 6/16 | 25/80 | 5/16 | 7,595 | 551 |

Both solved `payload`. The text guide also solved `banner`, `padding`, `lookup` and `overhead`. For example, the model used `text.trim(label)` to remove extra spaces. The earlier answer printed the label unchanged. No passing answer regressed. Eleven tasks still failed, including joining initials and counting characters. These tasks exercise operations shown in the prompt. The result measures use of those examples on new requests. It says little about other kinds of programs. We kept the general guide as the default.

Use `target/release/blasto doc --agent=text` for the text prompt, or `doc --agent=read` for the named-input reading prompt below. Both work offline. [Results by task](text-trial.json) include the measured context and suite hashes.

## Text adapter

**Keep the plain model for reading.** Training a small add-on called a LoRA helped Qwen write some text programs. It also cut correct output predictions from eight to four on the same 32 reading questions.

For example, we asked for a bin label in capitals with extra spaces removed. Given `"  b37  "` the plain model left spaces around `B37`. The trained model wrote `text.upper(text.trim(bin))` and got `B37`. The guide already shows this pattern. On a different request to remove spaces, the trained model kept only the first character.

| Requests | Setup | Compiled | Correct inputs | Complete programs | Prompt tokens | Answer tokens |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [New 16](text-transfer.json) | Text guide | 6 | 17/80 | 3 | 7,545 | 555 |
| New 16 | Same guide with LoRA | 9 | 30/80 | 6 | 7,545 | 705 |
| [Earlier 16](text-writing.json) | Text guide | 6 | 25/80 | 5 | 7,595 | 551 |
| Earlier 16 | Same guide with LoRA | 11 | 35/80 | 7 | 7,595 | 777 |

We fixed the [guide](contexts/text.txt), settings and training plan before scoring. Only the task and guide went into each request. The main comparison uses 16 new requests with five inputs each. We checked the first reply by hand for safety, then required a working build, every expected line on native Linux and WASI, matching input types and passing inline tests. No compiler edits or retries. We used the [compiler from PR 61](https://github.com/blastoinc/blasto/pull/61) for the new answers. We reused the earlier untuned replies for both replays.

- On new requests the adapter gained `bin`, `datestamp` and `route` and lost none. Ten programs still failed. A solution that compiles can still be wrong. The gate program printed two versions of a gate code instead of adding the word “Gate”.
- On earlier requests it gained `caption`, `preview` and `route` and lost `padding`. The two suites use `route` for different requests. The adapter repeated code up to the 384-token limit on `lettering` and `rotation`. Both counted as failures.
- As a separate regression check, we reused the [32 reading questions](blind-reading.json) with named inputs and the same reading guide. Each run used 8,961 prompt tokens. Answer tokens went from 193 to 138. The adapter lost `carwash`, `hike`, `folder` and `locker` and gained none. [Full counts and fingerprints](text-adapter.json) keep the three comparisons separate.

The examples cover familiar text operations. The guide shows how to trim and capitalize a label and how to check a prefix. Training includes replacing characters and repeating text. Several questions use the same pattern with different words. This small result says little about unfamiliar programs. Test new combinations and another model before recommending a default. Keep the adapter off when predicting output.

## Reading

We gave the model a complete program and its arguments. It predicted the printed lines without executing the source. We scored exact text, allowing one optional final newline. A code fence, changed line break or truncated answer fails. The expected output was checked independently on Linux and WASI.

| Setup | [First 16](reading.json) | [Next 24](fresh-reading.json) | [Blind 32](blind-reading.json) |
| --- | ---: | ---: | ---: |
| Previous guide with positional inputs | 6 | 2 | 4 |
| Short writing guide with positional inputs | 5 | 1 | Unmeasured |
| [Reading guide](contexts/reading.txt) with named inputs | 7 | 8 | 8 |
| Reading guide, named inputs and reading LoRA | 6 | 7 | 7 |

The first 16 and next 24 helped us explore prompts. A separate author then wrote 32 unseen programs. We fixed the reading prompt and training settings before scoring this last set. The reading guide and the input format changed together. We cannot isolate which change helped. Even the best setup missed three out of four on the blind set.

For a text argument, show `name = "Jo"` beside the program. For an integer, show `count = 3`. Each print writes one line. This takes less space than the previous guide. On the blind set it used 8,961 input tokens instead of 73,331.

We also moved the named inputs around on the first 40 development programs. Keeping the labels after the program scored 15/40. Placing them before `main` scored 14/40. Putting them inside `main` as comments scored 13/40. Replacing the parameters with literal bindings and keeping the types as comments scored 12/40. These were prompt variations only. We kept the original named format for the recommendation.

An untuned model with no guide and one with the original link index each got 5/16 on the first set. The mixed adapter got 6/16 with the previous guide and 6/16 without it. Asking for an execution table and a final `OUTPUT` section with the short writing guide got 4/16 and used 1,559 output tokens. Predicting the lines directly used 64 output tokens in total.

## How we tested LoRA

LoRA trains a small set of extra weights with the base weights held fixed. We trained locally on CPU, without external inference or automatic uploads. Each run changed 311,296 parameters in the last eight attention layers. We used rank 8, alpha 16, query and value projections, batch size four, seed 42 and loss only on the model answer. No guide was included in training. Each run started from the same untouched base model.

| Trial | Verified training data | Steps | Learning rate |
| --- | --- | ---: | ---: |
| Mixed | [30 writing and 18 reading tasks](train.json), two passes | 24 | 0.0005 |
| Reading | [96 reading tasks](read-train.json) from 32 patterns, one pass | 24 | 0.0002 |
| Text | [64 writing tasks](text-train.json), two passes | 32 | 0.0002 |

Separate authors drafted the training and evaluation examples. Before training the text adapter we replaced overlapping tasks and checked both sets again. We froze the data before scoring any replies. [Check the data](verify_data.py) rejects duplicate source across those files, the reading sets and the writing references with saved source, then compiles each example and compares exact output. Familiar concepts can still overlap. These small trials do not settle whether a larger training set or another model would help.

## Repeat the measurements

Use Linux, Python 3.12, the [pinned compiler and local server](README.md#how-to-repeat-the-run) and the same model file. Use the scripts from the current checkout. No model runs in CI. Set `cli` to the executable built at `e932b5d` for the original pilot. Use the current development build to check the reference data, since some examples use newer library calls. Run from the repository root.

```sh
bench=benchmarks/open-model
out=$(mktemp -d)
model=qwen2.5-coder-1.5b-instruct
cargo build --release --locked
python3 -I "$bench/verify_data.py" --blasto target/release/blasto
python3 -I "$bench/generate.py" --model "$model" --read --blind --bind --context "$bench/contexts/reading.txt" --out "$out/reading"
python3 -I "$bench/read_score.py" --blind "$out/reading"
python3 -I "$bench/generate.py" --model "$model" --fresh --context "$bench/contexts/short.txt" --out "$out/writing"
```

Use `--fresh` instead of `--blind` for the second reading set. Omit both for the first. For the positional baseline, leave off `--bind` and use `contexts/updated.txt`. The direct reading budget is 64 answer tokens. Generation and execution tables have a limit of 384. Each question is independent. Temperature is zero and the seed is 42.

**Review each reply before compiling or running it.** Use an isolated, disposable machine with no network access, personal files or credentials. The scorer runs native programs and requires Node for WASI. Skip unsafe replies and record them separately as failures. The reading scorer treats predictions as text.

```sh
python3 -I "$bench/score.py" --blasto "$cli" --fresh --reviewed "$out/writing"
```

To repeat one correction, set `new_cli` to a build of `00697ed`. Keep the first writing replies unchanged. The checker invokes a compiler on the reviewed first answers. The new answers still need separate manual review before scoring. Use `--restart` with a different destination to repeat the second trial.

```sh
python3 -B "$bench/correct.py" --blasto "$new_cli" --reviewed "$out/writing" --out "$out/retry"
```

To repeat the compiler trial use the development compiler with `check --suggest` throughout. Substitute `contexts/updated.txt` or `contexts/short-builtins.txt` and new directories for the other prompts. For the older 16-task replay, omit `--blind` from `correct.py` and use `--fresh` with `generate.py` and `score.py`. For those 16 tasks also review each mandatory loop and helper call by hand. The `checked_pass` field covers the automated checks only. The correction script copies the input token counts and records `compiler_edits` on changed answers. It never sends a model request with `--suggest`.

```sh
dev=target/release/blasto
python3 -I "$bench/generate.py" --model "$model" --blind --context "$bench/contexts/short.txt" --out "$out/first"
# Read every answer before continuing.
python3 -I "$bench/score.py" --blasto "$dev" --blind --reviewed "$out/first"
python3 -B "$bench/correct.py" --blasto "$dev" --blind --suggest --reviewed "$out/first" --out "$out/copies"
# Review the changed copies before running them.
python3 -I "$bench/score.py" --blasto "$dev" --blind --reviewed "$out/copies"
```

For the text comparison, use the same local server and run the following commands twice with separate output directories. Compare `contexts/short-v2.txt` with `contexts/text.txt`. Score the first reply only.

```sh
python3 -I "$bench/generate.py" --text --model "$model" --context "$bench/contexts/text.txt" --out "$out/text"
# Review all replies before compiling or running them.
python3 -I "$bench/score.py" --text --blasto target/release/blasto --reviewed "$out/text"
```

For the [text adapter comparison](#text-adapter), substitute `--transfer` for `--text` in **both** commands above. Keep `contexts/text.txt` for both models. Run once with the server as shown in the original study, then again with the adapter. Use separate directories. Repeat with `--text` for the earlier questions. For the reading check use `--read --blind --bind` with `contexts/reading.txt` and the reading scorer above.

For a training run, use a separate environment with PyTorch 2.8.0 CPU, Transformers 4.57.3, PEFT 0.17.1, Accelerate 1.11.0 and gguf 0.17.1. Download the [pinned Qwen checkpoint](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct/tree/2e1fd397ee46e1388853d2af2c993145b0f1098a) into `base`. Include `config.json`, `tokenizer.json`, `tokenizer_config.json`, the license and `model.safetensors`. The weights have SHA-256 `c1b9b30e907950516ba3c646bdf570d8084c25a6410a0cdca80cf04b11bc13a8`. Use a CPU with bfloat16 support and enough memory for the full checkpoint and training activations.

```sh
HF_HUB_OFFLINE=1 python3 -B "$bench/train.py" --reading base "$out/adapter"
python3 -B "$bench/export.py" "$out/adapter" "$out/reader.gguf"
```

Omit `--reading` for the mixed experiment. For the text trial use `--text` in place of `--reading` and a new output path. Restart the same llama.cpp server with `--lora "$out/reader.gguf"` added to the command. Repeat generation and scoring into fresh directories. The adapter is optional and stays outside Blasto. The compiler has no Python or model dependency for `doc --agent`.
