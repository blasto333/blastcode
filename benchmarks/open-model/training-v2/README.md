# Practice reading and writing Blasto

Start with a [crate label](projects/short.json). Try a [ferry timetable](projects/group_a.json). Then try a [cabin booking report](projects/large_a.json). These are practice programs. To measure what a model can do on its own, [give it different problems](../compact/ACTIONS.md).

## Use the saved examples

The archive has **880 TypeScript-style Blasto programs** and **6,413 test inputs**. Use [the compiler from this checkout](../../../README.md#install-from-source) to run these programs. The published 0.4.0 packages use the earlier syntax. Keep the [benchmark questions](../evaluation/) and [TypeScript comparison](../typescript/) out of all training and teacher prompts.

The [offline checks](test_separation.py) compare training examples with the [multiline tasks](../lines/) and [project tasks](../project-tasks/). They flag repeated prompts, IDs and code patterns, including renamed variables and changed constants. Review related tasks by hand too.

Run these offline exports from the repository root with Python 3.12 or newer. Choose new filenames each time.

```sh
python3 -IB benchmarks/open-model/training-v2/export_pool.py --out pool.jsonl
python3 -IB benchmarks/open-model/training-v2/practice.py --skill read --out read.jsonl
python3 -IB benchmarks/open-model/training-v2/practice.py --skill read --all-reading --out read-all.jsonl
python3 -IB benchmarks/open-model/training-v2/practice.py --skill write --out write.jsonl
python3 -IB benchmarks/open-model/training-v2/practice.py --skill write --size long --out apps.jsonl
```

- **Archive.** Each line in `pool.jsonl` contains the original `file`, `origin` and a `row` with `id`, `kind`, `task`, `source` and `cases`. A case holds the list of arguments and the expected printed text without the final newline.
- **Reading.** Each line in `read.jsonl` contains two chat messages. The user provides the code with named inputs. The reading export leaves out standalone test assertions so they cannot give away the answer. The original programs and writing answers keep those tests. The assistant predicts exactly what it prints. Each reading case becomes one example.
- **Writing.** In `write.jsonl` the user requests a program. The assistant gives the complete code. The test answers stay out of the prompt. One program with 15 test inputs gives one writing example.
- **Size.** Choose `short` for 1–12 nonblank lines, `medium` for 13–49 or `long` for 50 or more. The default is `all`. Check the number of tokens with the model's tokenizer before training. The exporters preserve complete examples and never run the programs, contact a model or train one.

### Snapshot after the first expansion

| Source | Programs | Test inputs |
| --- | ---: | ---: |
| Four [earlier experiments](../EXPERIMENTS.md) | 400 | 937 |
| [Helper writing](helpers/REVIEW.md) and [loop reading](loops/REVIEW.md) | 96 | 288 |
| [Mixed writing](mixed/programs.json) | 12 | 47 |
| [First hosted batch](generated/) | 8 | 50 |
| [Small programs and apps](projects/) | 44 | 291 |
| [Two-step calculations](composed.json) | 320 | 4,800 |
| **Total** | **880** | **6,413** |

The 354 reading programs give 834 reading examples. The other 526 programs teach writing. Four are 93–96 nonblank lines. Use `read-all.jsonl` to turn every verified input into a reading exercise, including the writing programs. It contains 6,413 predictions, with 39 from the four longest apps. This includes the 834 original reading pairs. Pick one reading file to avoid duplicates. Sample across families so the 4,800 calculation pairs do not dominate. We still need more long programs and multi-file apps. [Two public exercises](external/) are separate from this pool.

A new practice set does not change an existing model. The [192-program trial](../FOCUS.md) used 48 patterns with four variations each. The original `train.py` still uses its pinned inputs. The full pool has not been used to train an adapter. Before doing so, check the rights for the intended model, group related exercises together and balance skills. Start with the untuned model and keep the same independent exam after training.

### Check the pilot adapter inputs

The optional `train.py --focus` run uses only the public [reading guide](../evaluation/reading.txt) shared with the untuned comparison and the 192 verified training programs. It reads no evaluation questions or answers. The guide is frozen so a later change to CLI help cannot invalidate an experiment.

With the local Qwen2.5-Coder 1.5B chat tokenizer, the 576 complete reading pairs used 233 to 299 tokens. The old 256-token limit would reject 397 pairs. We allow 320 for this run and keep the other pilots at 256. Training stops if any answer would be cut off. This was a tokenizer check, with no adapter training.

## Generate a new batch

### Without a model

[Twenty starting calculations](amounts.py) including [eight activities](activities.py) combine with [16 follow-up steps](adjustments.py) to make 320 practice programs. Each has 15 cases built from separate Python calculations. These share parts. They do not represent 320 unrelated problems.

```sh
python3 -IB benchmarks/open-model/training-v2/compose.py > practice-copy.json
cmp practice-copy.json benchmarks/open-model/training-v2/composed.json
```

To add a skill, add a new calculation, matching Blasto source and independent checks. Review the new programs and compare outputs in isolation on native Linux and WASI before adding them to the archive.

### With GPT, Claude or Gemini

1. On `main` open **Actions → [Generate Blasto training programs](https://github.com/blasto333/blasto/actions/workflows/training.yml) → Run workflow**. Only the owner can request a batch. Choose a provider and 1, 4 or 8 programs. Leave **Allow one paid call** off for a preview. The summary shows the number left and maximum request count.
2. Pick a model supporting structured JSON. Leave `model_id` blank for your [environment default](../../../docs/GITHUB_ACTIONS.md#set-up-claude-openai-or-gemini-manually) or supply a model ID for this run. Check the provider's terms on training and publication. To spend money, start with one, check the cost box and approve the protected environment if prompted.
3. The teacher gets a guide and up to eight numeric exercises. It sees names, tasks and function headers. Tests and answers stay private to the verifier. A confirmed run allows one request with up to 4,096 output tokens and a 60-second timeout. Input tokens may also cost money. There are no automatic retries. A rerun cannot make another call.
4. A separate job without a model key checks the structure, supplies `main` and tests the proposed helpers on native Linux and WASI in isolated Docker containers. The job stops if isolation fails. Failed or duplicate helpers are dropped. If none pass, no PR opens.
5. A writer without model credentials reconstructs the accepted rows and opens a draft with new `generated/train_*.json` files. It never executes the proposed code. Review for hardcoded answers and repeated ideas. Finish or close the draft before starting another batch. Only files already on `main` are skipped. The owner must permit Actions to create PRs in **Settings → Actions → General → Workflow permissions**.

The first eight [lessons](lessons.json) are saved. There are 320 further prompts using [different follow-up steps](teacher_steps.py). `start` is a zero-based position in the full list of 328. Leave it at 0 or choose a later starting point to skip a difficult group. The search wraps around. If all lessons are saved, the action makes no request. Add new rules through review.

## Check variety before training

```sh
python3 -IB benchmarks/open-model/training-v2/curriculum.py --count 8
python3 -IB -m unittest discover -s benchmarks/open-model/training-v2 -p 'test_*.py'
node benchmarks/open-model/training-v2/test-teacher.mjs
```

The [duplicate screen](diversity.py) ignores names, literal values and comments but keeps types, operators and repeated uses of variables. It found 673 code patterns in this snapshot. Different programs can look alike, and similar solutions can look different. Keep whole problem families, including translations, out of the exam. Check the [benchmark settings](../compact/ACTIONS.md) for the actual number of questions per model. CI checks the tooling offline without model requests or running generated answers.

## Download practice examples from GitHub

1. The repository owner can open **Actions → [Export Blasto practice examples](https://github.com/blasto333/blasto/actions/workflows/practice.yml) → Run workflow** on `main`. Choose `all`, `short`, `medium` or `long` for the chat files. Start a fresh run for each export.
2. Check the counts in the run summary. The workflow reproduces `composed.json` and tests both exporters offline. It needs no model keys and never runs the Blasto programs, calls a model or trains one.
3. Under **Artifacts**, download `blasto-practice-<size>` within 14 days and unzip it. Every download includes the full `pool.jsonl` archive. The size choice filters `read.jsonl`, `read-all.jsonl` and `write.jsonl`. Choose `long` for four writing examples and 39 predictions in `read-all.jsonl`. The original reading-only file is empty for that size.

From the extracted folder, check all four files against the included manifest.

```sh
sha256sum --check SHA256SUMS
```
