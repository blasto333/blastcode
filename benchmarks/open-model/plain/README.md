# Should Blasto look more like TypeScript?

**Six-model experiment.** These are two ways of spelling the same program. Both should print 12 when a box holds four pencils and you have three boxes.

Current Blasto takes a typed input and prints the answer.

```blasto
fn main(boxes: u32) {
    print(boxes * 4)
}
```

```output
12
```

This second spelling works only in the experimental translator.

```typescript
function main(boxes: u32) {
    print(boxes * 4);
}
```

[Review the study design](DESIGN.md) · [Read the proposed syntax examples](typed.txt) · [Compare the current spelling](plain.txt) · [See all equivalent examples](typed.json)

Both spellings use Blasto’s integer types, text functions and printing rules. The translator parses a small subset with TypeScript 5.9.3 and produces ordinary Blasto. The Blasto compiler checks types. No JavaScript from a model runs. The subset accepts typed functions, helpers with a final return, local variables, conditions and simple expressions. It leaves out loops, methods on values, modules and JavaScript coercions. A rejection can mean a valid TypeScript feature lies outside this subset.

## What changed across six models?

**Four models read more programs correctly with the proposed spelling. One tied and one slipped.** Across six models, predictions improved from 25 to 33 out of 144. Both spellings produced 18 working programs. We recommend keeping the current spelling while we test more kinds of programs.

Each model saw the same 24 reading tasks and 24 writing tasks without loops. Reading requires exact output, allowing one final newline. A complete program must compile, use the requested input names and types in order, pass any inline tests and produce all five expected outputs with exit status zero on both native Linux and WASI. These scores use the first reply with no compiler help.

| Base model | Read Blasto | Read proposed | Write Blasto | Write proposed | Translator rejections |
| --- | ---: | ---: | ---: | ---: | ---: |
| Qwen2.5-Coder 0.5B | 4 | 5 | 1 | 1 | 6 |
| Qwen2.5-Coder 1.5B | 8 | 11 | 12 | 12 | 7 |
| SmolLM2 360M | 1 | 2 | 0 | 0 | 13 |
| SmolLM2 1.7B | 2 | 6 | 2 | 1 | 8 |
| Llama 3.2 1B | 4 | 3 | 0 | 0 | 6 |
| Llama 3.2 3B | 6 | 6 | 3 | 4 | 8 |
| **Total** | **25** | **33** | **18** | **18** | **48** |

Pairing each model's answers by task, the proposed spelling gained 10 reading answers and lost two. It gained seven working programs and lost seven. The translator rejected 48 writing replies, including uses of `.length` on strings. Another 24 writing replies for that spelling were unfinished, including 18 from Llama 1B. All counted as failures. The small sample, limited translator and models' familiarity with each spelling leave the syntax decision open.

### Keep the exam separate

The [offline check](test_trial.py) compares all 64 original Blasto programs, including the loop exercises below, with every program selected by the [practice exporter](../training-v2/export_pool.py). It rejects matching source and matching code patterns after replacing names and literals. A new practice batch joins the check when it joins the export. Related problems can still use different patterns, so check the ideas by hand too.

## Which Blasto guide helped?

This comparison includes loops, giving each model 32 questions per skill. `public` uses the [saved public guide](llms.txt). For reading, `plain` uses [short instructions](../contexts/focus.txt) with named inputs. For writing, `cards` uses the [earlier four examples](../contexts/cards.txt) and `plain` uses the [revised examples](plain.txt). Writing shows **first try → after one reviewed compiler pass**. Unchanged attempts stay in the count.

| Base model | Read public | Read plain | Write public | Write cards | Write plain |
| --- | ---: | ---: | ---: | ---: | ---: |
| Qwen2.5-Coder 0.5B | 4 | 5 | 2 → 3 | 0 → 0 | 1 → 1 |
| Qwen2.5-Coder 1.5B | 4 | 8 | 11 → 12 | 12 → 13 | 14 → 15 |
| SmolLM2 360M | 0 | 1 | 0 → 0 | 0 → 0 | 0 → 0 |
| SmolLM2 1.7B | 2 | 2 | 0 → 0 | 1 → 1 | 3 → 3 |
| Llama 3.2 1B | 1 | 4 | 0 → 0 | 0 → 0 | 0 → 0 |
| Llama 3.2 3B | 9 | 7 | 4 → 5 | 2 → 2 | 4 → 4 |
| **Total** | **20** | **27** | **17 → 20** | **15 → 16** | **22 → 23** |

Short reading instructions with named inputs raised correct predictions from 20 to 27 out of 192, with 16 gains and nine losses. Revised writing examples raised complete first attempts from 15 to 22 out of 192 compared with the earlier examples, with nine gains and two losses. Of the 78 revised attempts that compiled, 23 produced every expected output and 22 passed all checks.

The unwanted literal `" #"` appeared in 60 replies with the earlier examples and none with the revision. The revised guide also changed wording and the list of text functions, so we cannot isolate which change helped. On the eight two-line number tasks per model, Qwen 1.5B rose from four complete programs to six. Llama 3B rose from zero to one. The other four models solved none with either set of examples.

## Separate reading adapter comparison

With the same 32 `plain` requests per skill, the [existing reading adapter](../FOCUS.md) raised Qwen 1.5B from 8 to 11 correct predictions, with six gains and three losses. Both versions solved the same 14 writing tasks on the first try and the same 15 after compiler help. The tables above exclude the adapter.

## How long were the programs?

Run `python3 -IB size_report.py` here to print a Markdown table by model, family and guide. It checks [results.json](results.json) against the [saved observations](evidence/) before counting nonblank lines in each reference program. It shows `public`, `plain` and a separate adapter row. Each family's **All** row combines its base models' attempts on the same questions.

Five reading and ten writing references have 1–4 lines. The other 27 reading and 22 writing references have 5–11 lines. For example, with `plain`, Qwen 1.5B wrote 4/10 complete programs in the shorter group and 10/22 in the longer group. Compiler help raised the latter to 11/22. Task types differ between groups. There are no references in the 12–30 or 31+ line groups, so this study cannot tell us how well the models handle longer programs.

## Reading the saved results

[results.json](results.json) gives scores by model, skill and guide. Use `plain.non_loop` for comparison with `typed`. The `numbers` section covers two-line number requests. The overall usage totals include 1,248 base requests and 64 adapter requests. Of those 1,312 replies, 132 were unfinished and counted as failures. Llama 1B alone left 86 unfinished. The run used 1,394,371 input tokens and 89,065 output tokens. Median response time was 1.64 seconds and 95% took at most 16.61 seconds. Shared CPU time and prompt caching affect these times.

Fourteen first attempts had a native/WASI disagreement. In all 26 affected cases the printed text matched across targets, but the failed runs returned 101 on native Linux and 1 on WASI. The [broader experiment](https://github.com/blasto333/blasto/pull/117) uses different tasks. Keep its scores separate.

## What we checked before generation

Three authors supplied 32 reading questions and 32 writing requests. One reading loop matched an existing training example after masking literals and identifiers, so we replaced it before freezing prompts. None of the 64 final references matched a masked source from the [508-program training pool](https://github.com/blasto333/blasto/pull/115). A second screen against the [expanded set of 880](https://github.com/blasto333/blasto/pull/123) also found no matches. Similar algorithms are still possible. Keep these files out of training.

All 192 reference cases in current Blasto and 144 cases in the TypeScript-style subset matched on native Linux and WASI. Only the 24 non-loop tasks per skill enter the direct syntax comparison. The [frozen requests](protocol.json) cover six small models plus a separate reading adapter comparison. Collection uses no hosted models.

## Try the translator

Use a disposable checkout. From this directory, with Node 24 and npm installed, run the following commands. TypeScript is only a development dependency of this experiment.

```sh
npm install --ignore-scripts --no-save --no-package-lock typescript@5.9.3
node --test lower.test.cjs
echo 'function main(boxes: u32) { print(boxes * 4); }' | node lower.cjs
```

The last command prints Blasto source. Review it before building it. The normal compiler and public site still use the existing language.

## Check a frozen run

These commands use Python 3.12 or newer. They neither contact a model nor execute any model answers.

```sh
python3 -IB trial.py --verify
python3 -IB audit.py > /tmp/checked-study.json
cmp results.json /tmp/checked-study.json
python3 -IB size_report.py
python3 -IB -m unittest discover -s . -p 'test_*.py'
```

The audit requires exactly the JSONL files listed in [the review manifest](evidence/reviewed.json). It checks their hashes, request order, replies, prepared Blasto source and reviewed edits. It recounts passes from the saved output and exit status for both targets. The default audit uses the saved translations and rejections and needs only Python.

To reproduce the translations and rejections too, install TypeScript 5.9.3 as shown above and run these commands.

```sh
python3 -IB audit.py --translations > /tmp/checked-translations.json
cmp results.json /tmp/checked-translations.json
```

Neither check reruns the programs. The audit can detect inconsistencies in the saved files. It cannot prove which model produced a reply or authenticate a recorded process run.

For a fresh run, follow the [local server setup](../README.md#how-to-repeat-the-run) with llama.cpp b8076, one slot, port 18437 and the alias and verified file from [models.json](models.json). Check licenses. For example, run `python3 -IB trial.py --model qwen15 --out /tmp/qwen15.jsonl`. Restart the server between models. For the adapter use the [FOCUS](../FOCUS.md) adapter digest from the protocol, restart Qwen 1.5B with that adapter loaded and add `--adapter` with a fresh output path.

## Review first, then score offline

The [worker](https://github.com/blasto333/blasto/tree/86261bdc0c9fd981421a0389467e8a469a71fced/benchmarks/open-model/compact) uses Linux Bubblewrap, a new temporary folder per answer, no external network, a cleared environment and resource limits. Use a disposable machine with no credentials or private data, Python 3.13, Node 24, Rust 1.88.0 with `wasm32-wasip1` and the Blasto release build at commit `8d1fbf5`. A namespace shares the host kernel.

In a checkout containing the worker commit, export its files to a new empty folder. Set `cli` to the absolute path of the Blasto executable. Start by verifying the trusted controls.

```sh
worker=$(mktemp -d)
git -C ../../.. archive 86261bdc0c9fd981421a0389467e8a469a71fced benchmarks/open-model tests/wasi.mjs | tar -xC "$worker"
python3 -IB check.py --worker "$worker" --blasto "$cli" --references > /tmp/control-check.jsonl
cmp controls.jsonl /tmp/control-check.jsonl
```

Review all the writing answers as text. Use `python3 -IB prepare.py /tmp/qwen15.jsonl > /tmp/prepared.jsonl` to translate the supported subset. Inspect every prepared program too. Stop on unsafe code. Use `sha256sum` to record the exact hashes of the answers and prepared files as `answers` and `prepared`.

```sh
python3 -IB check.py --worker "$worker" --blasto "$cli" --records /tmp/qwen15.jsonl --answers "$answers" --prepared "$prepared" --suggestions > /tmp/edits.jsonl
```

Inspect every suggested copy before recording its SHA-256 as `edits`. Supply that digest even if the file was empty.

```sh
python3 -IB check.py --worker "$worker" --blasto "$cli" --records /tmp/qwen15.jsonl --answers "$answers" --prepared "$prepared" --edits "$edits" > /tmp/observations.jsonl
```

These are research tools. They do not change compiler defaults or apply edits to a project.
