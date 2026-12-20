# Give small models more kinds of practice

A small model should learn to count bus stops, skip blank names and handle a bus that comes back to the same stop. Changing “Hill” to “Park” adds a new input. Removing repeated stops teaches a new operation. See the [12 mixed programs](mixed/programs.json).

## Use the saved examples

The current export has **516 TypeScript-style Blasto programs** and **1,322 inputs**. It includes 354 reading and 162 writing programs. Eight [generated programs](generated/) added 50 inputs to the initial count below. We ran all 1,322 cases on Linux and WebAssembly. The [benchmark questions](../evaluation/) and [TypeScript comparison](../typescript/) are evaluation data. Keep them out of all training and teacher prompts.

From the repository root with Python 3.12 or newer, choose a new output file.

```sh
python3 -IB benchmarks/open-model/training-v2/export_pool.py --out pool.jsonl
```

Each line contains a program's original `file`, its `origin` and one `row` with `id`, `kind`, `task`, `source` and `cases`. For writing, pair the request with the program. For reading, pair the program and one input with the expected output. Each case is a pair of argument strings and the printed answer, without its final newline. Keep the whole file together when comparing training sets. The exporter leaves existing files intact. It never runs code or trains a model.

| Available at the first export | Programs | Test inputs |
| --- | ---: | ---: |
| Four separate [previous experiments](../EXPERIMENTS.md) | 400 | 937 |
| [Helper writing](helpers/REVIEW.md) and [loop reading](loops/REVIEW.md) | 96 | 288 |
| [Mixed writing](mixed/programs.json) | 12 | 47 |
| Total | 508 | 1,272 |

The first export included 354 reading programs and 154 writing programs. The [192-program set](../FOCUS.md) was one of the four experiments. Its 48 patterns each had four variations. We have not trained one model on the full pool. The original `train.py` still uses its pinned files. This export is for a future training run after checking lengths, coverage, data rights and the evaluation split.

### Check the pilot adapter inputs

The optional `train.py --focus` run uses only the public [reading guide](../evaluation/reading.txt) shared with the untuned comparison and the 192 verified training programs. It reads no evaluation questions or answers. The guide is frozen so a later change to CLI help cannot invalidate an experiment.

With the local Qwen2.5-Coder 1.5B chat tokenizer, the 576 complete reading pairs used 233 to 299 tokens. The old 256-token limit would reject 397 pairs. We allow 320 for this run and keep the other pilots at 256. Training stops if any answer would be cut off. This was a tokenizer check, with no adapter training.

## Generate a new batch

Once the [workflow](../../../.github/workflows/training.yml) is on `main`, the owner can request one hosted call. Choose a model that supports structured JSON. Confirm that its provider terms permit your intended training and publication. Keep all keys in the [blasto-models environment](../../../docs/GITHUB_ACTIONS.md#set-up-claude-openai-or-gemini-manually). The existing repair credentials can be reused.

1. Go to **Actions → Generate Blasto training programs → Run workflow** on `main`. Pick OpenAI, Anthropic or Gemini and a maximum of 1, 4 or 8 lessons. Start with one. Check the box to allow the cost. Approve the protected environment after checking the commit.
2. The large model sees a short guide plus each lesson's name, task and first line. Tests and expected answers stay out of the request. It has one request with up to 4,096 output tokens and a 60-second timeout. Input tokens may also cost money. A full rerun cannot make a second paid request. Start a fresh run to ask again.
3. A separate job has no model key. It screens the source, supplies a fixed `main` and adds tests from [lessons.json](lessons.json). Only a numeric helper with the requested signature is allowed. The Linux SDK runs the tests on native code and WASI in separate offline Docker containers. If Docker cannot enforce isolation, verification stops. Nothing falls back to running a proposal directly on the runner.
4. The last job has no provider key and executes no candidate. It reconstructs each data row, checks for duplicates and writes new `generated/train_*.json` files on a fresh branch. It opens a draft PR. Review the actual code and cases for hardcoded answers, unintended behavior and overlap. Confirm code review and CI before merging. A later export includes the accepted files.

The draft uses GitHub's built-in token. Under **Settings → Actions → General → Workflow permissions**, the repository must allow GitHub Actions to create pull requests. If creation is blocked, check the logged comparison link and commit before opening one manually. No token with broader access is needed.

Eight initial lessons cover different calculations and branches. Each has independently checked examples. The workflow takes the first unsaved lessons in order. Finish or close a draft before requesting another batch. A malformed batch can stop the request. Individual helpers that fail the second job's duplicate, structure or behavior checks are dropped. If none survive, no draft opens. Extend the lesson file and the independent calculations in `test_separation.py` through review to teach another skill.

## Check variety before training

```sh
python3 -IB benchmarks/open-model/training-v2/diversity.py --candidates benchmarks/open-model/training-v2/mixed/programs.json
python3 -IB -m unittest discover -s benchmarks/open-model/training-v2 -p 'test_*.py'
node benchmarks/open-model/training-v2/test-teacher.mjs
```

The first command compares a candidate file to the 496 historical programs. It flags repeated text and similar structures after hiding names, comments and literal values. It keeps operators, types and repeated uses of variables. The historical programs have 289 different token patterns. The 12 mixed programs added 12. The live verifier also checks mixed and previously generated files.

This is an estimate. Different programs can look alike, and similar solutions can look different. The offline tests check for exact source reuse against the existing reading and writing references that include code. A separate author should hold back whole problem families, including paraphrases, before training. Never include benchmark answers in lessons. Compare the plain and trained small models on the same unseen tasks. Measure reading, writing and repair separately.

The new mixed cases passed on native Linux and WASI. To recheck those reviewed programs locally in a disposable environment, build a current CLI and run `python3 -IB benchmarks/open-model/training-v2/mixed/verify.py --blasto target/release/blasto`. Never use this local command on an unreviewed batch. Ordinary CI tests the adapters, filters, archive and writer offline. It sends no requests and executes no model replies.
