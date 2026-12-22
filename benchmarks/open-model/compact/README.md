# How much can a small model do with a short guide?

> Historical study using earlier syntax. See the [current language comparison](../typescript/) and [current examples](../evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

**Four examples saved 84% of the input tokens for writing. Both guides led to six working programs in 48 attempts.** The shorter guide solved five problems that the public guide missed and lost five others. Choose it to save space. Keep testing what the program actually does.

[Run a benchmark in GitHub Actions](ACTIONS.md) · [Repeat the 16 syntax experiments](SYNTAX.md) · [View scores by task](results.json)

For example, ask for one line per lap, followed by `Finish`. If the runner has done zero laps, the only line should say `Finish`. Llama 3B always printed lap one. The compiler corrected a text call in two copies of that answer. Both now built. Both still failed the zero-lap test.

## Results on fresh programs

Two authors independently prepared [eight reading questions](read.json) and [eight writing requests](write.json). We froze the [protocol](protocol.json) in [0b679f7](https://github.com/blastoinc/blasto/commit/0b679f733da415680da39246f80958c5e71a8b57) before asking any model. Each row below uses the same 8 tasks × 6 models. That gives 48 attempts per skill, with only eight distinct questions. These programs are separate from the original syntax tests.

| Reading | Exact answers | Prompt tokens | Answer tokens |
| --- | ---: | ---: | ---: |
| [Public llms.txt](llms.txt) and arguments in order | 3/48 | 136,912 | 284 |
| [Short instructions](../contexts/focus.txt) and named inputs | 5/48 | 5,814 | 415 |
| [Reading examples](../contexts/reading.txt) and named inputs | 5/48 | 13,910 | 599 |

The first comparison changes two things at once. The last two rows change only the guide. One additional prediction was right with examples and one was lost. The model never ran the program. We allow one optional final newline. Spaces, case, line breaks and extra explanations count.

| Writing, first attempt | Built | Right types | Right names | Correct cases /240 | All outputs | Complete | Prompt tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public llms.txt | 23 | 21 | 17 | 47 | 7 | 6 | 137,050 | 3,177 |
| [Four examples](../contexts/cards.txt) | 23 | 22 | 22 | 36 | 6 | 6 | 22,138 | 4,088 |
| Four examples plus the opening line of main | 21 | 21 | 21 | 30 | 4 | 4 | 23,122 | 4,723 |

Each program must build and pass five cases on both native Linux and WebAssembly with WASI. Complete answers also take the requested parameter names and types in order and pass their own inline tests. The tasks permit any implementation. We remove one outer code fence and reject unfinished replies. The extra first line was shown in the prompt. The model remained free to ignore it.

One pass of compiler suggestions added one build and four correct cases to each of the last two rows. No complete score changed. Some failing runs exited with different status codes on native and WASI. Both targets must succeed. See [observations](runs.jsonl) and the two [suggested copies](edits.jsonl).

| Model | Read with public / short / examples | Write with public / four / first line | Median request | p95 request |
| --- | --- | --- | ---: | ---: |
| Qwen2.5-Coder 0.5B | 0 / 0 / 0 | 1 / 0 / 0 | 904 ms | 2,011 ms |
| Qwen2.5-Coder 1.5B | 2 / 3 / 4 | 3 / 3 / 2 | 1,957 ms | 5,493 ms |
| SmolLM2 360M | 0 / 0 / 0 | 0 / 0 / 0 | 1,105 ms | 10,281 ms |
| SmolLM2 1.7B | 0 / 0 / 0 | 0 / 2 / 2 | 1,948 ms | 6,198 ms |
| Llama 3.2 1B | 0 / 0 / 0 | 0 / 1 / 0 | 1,808 ms | 12,799 ms |
| Llama 3.2 3B | 1 / 2 / 1 | 2 / 0 / 0 | 3,674 ms | 8,878 ms |

Each score above is out of eight. [Server timings](server-times.jsonl) come from llama.cpp's total and generation times in response order, checked against token counts. Each row includes all 48 requests, prompt processing, prefix cache reuse, the first cold prompt and unfinished responses. They exclude server launch and compilation. We used four CPU threads on a shared AMD EPYC 9V74. Other tasks were running. Treat timings as observations, without ranking hardware or comparing them directly with hosted API round trips. The [Actions workflow](ACTIONS.md) measures client time.

## What changed with LoRA?

We tried the [existing reading adapter](../FOCUS.md) on Qwen 1.5B with byte-identical short reading and four-example writing requests. It lost the team banner prediction (3/8 → 2/8) and gained the tree stakes program (3/8 → 4/8). It helped reading in two [earlier comparisons](../REPEAT.md). Leave it optional. No other model used an adapter. No new training or paid calls were needed.

Neither text program passed completely in any condition. Next check combinations of trimming, case changes, counting and punctuation on fresh programs. Test what happens when a count is zero or exceeds a goal. A model can copy the wrong layout from an example. Keep older results visible and repeat with at least 32 fresh programs per skill before changing defaults.

## Audit without running replies

From this directory with Python 3.12 or newer, these commands need no model or network.

```sh
python3 -IB infer.py --verify
python3 -IB -m unittest discover -s . -p 'test_*.py'
python3 -IB report.py > /tmp/compact-report.json
cmp results.json /tmp/compact-report.json
```

The audit checks the [304 replies](records.jsonl), request hashes, coverage, timings, [reference observations](controls.jsonl), output checks and paired changes. It cannot prove that an operator used the claimed model or recorded the right process statuses. All reference outputs were checked on both targets. We checked for repeated sources in the training files. An additional comparison with the [508-program pool](https://github.com/blastoinc/blasto/pull/115) found no matching token sequences after masking names and literals. Similar algorithms can still occur.

## Run a new experiment

Use [the manual workflow](ACTIONS.md) with the [current files](../evaluation/). The archived collection script now only verifies the original 304 requests. The request audit uses the original training digest from commit `2c0977c`. The live training file has changed.

To test the current reference solutions in disposable Linux namespaces, set `cli` to the full path of a source build and run `python3 -IB replay.py --blasto "$cli" --references`. This requires Bubblewrap, Rust with `wasm32-wasip1` and Node.js 22 or newer. Review model answers and proposed edits separately before any execution.
