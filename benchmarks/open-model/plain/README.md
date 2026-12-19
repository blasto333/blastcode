# Should Blasto look more like TypeScript?

**Experiment in progress.** These are two ways of spelling the same program. Both should print 12 when a box holds four pencils and you have three boxes.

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

## First two models

Each row uses the same 24 reading tasks and 24 writing tasks. Reading means predicting the exact output. Writing means passing all checks on the first try.

| Qwen2.5-Coder | Read Blasto | Read proposed syntax | Write Blasto | Write proposed syntax |
| --- | ---: | ---: | ---: | ---: |
| 0.5B | 4 | 5 | 1 | 1 |
| 1.5B | 8 | 11 | 12 | 12 |

Across these two sizes, the proposed syntax gained five reading answers and lost one. It gained four working programs and lost four. Both models belong to the same family. The [broader experiment](https://github.com/blasto333/blasto/pull/117) tests loops, repairs and familiar library names on different tasks. Keep its scores separate.

The prototype rejected six answers from the smaller model and seven from the larger one, including `.length` on strings. All count as failures. The trial is still running. Keep the decision open until we have evidence across families and more features.

On all 32 questions per skill in ordinary Blasto, Qwen 1.5B predicted 4 outputs with the public guide and 8 with short instructions and named inputs. It wrote 11 complete programs with the public guide, 12 with the earlier four examples and 14 with the new examples. One compiler pass added one program to each. The two-line number tasks rose from 4 to 6 out of 8 with revised examples. This model never used the unwanted `" #"` in either condition.

Qwen 0.5B wrote two complete programs with the public guide, zero with the earlier examples and one with the new examples. The revision helped the larger model more. With the same new examples, adding the existing reading adapter to Qwen 1.5B raised reading from 8 to 11 out of 32, with six gains and three losses. It solved the same 14 writing tasks on the first try. Each version solved 15 after compiler help.

The results file includes separate token counts and response times. Other work shared the CPU during some runs, so treat speed as descriptive.

[Saved observations](evidence/) · [Scores and remaining models](results.json)

## What we checked before generation

Three authors supplied 32 reading questions and 32 writing requests. One reading loop matched an existing training example after masking literals and identifiers, so we replaced it before freezing prompts. None of the 64 final references matched a masked source from the [508-program training pool](https://github.com/blasto333/blasto/pull/115). Similar algorithms are still possible. Keep these files out of training.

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
python3 -IB -m unittest discover -s . -p 'test_*.py'
```

The audit checks saved file hashes, replies, outputs, edits and scores. It cannot prove a model was used or that recorded process observations are authentic. The syntax comparison is sensitive to unsupported prototype constructs, example choices and model familiarity.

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
