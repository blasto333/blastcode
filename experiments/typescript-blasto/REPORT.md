# Did TypeScript-style Blasto help?

**Only on some tasks and models. Keep this opt-in.** Qwen2.5-Coder 1.5B had the clearest improvement. With familiar APIs it read 13 programs correctly instead of 9 and wrote 6 complete solutions instead of 2. The smaller Qwen lost reading accuracy. No model made a successful one-line repair.

## Same 32 tasks per skill, six untuned models

Each skill has 192 attempts per column. **Current** is ordinary Blasto. **Syntax** changes the spelling and keeps Blasto calls. **Familiar** uses the same new syntax with methods and `console.log`.

| Measure | Current | Syntax | Familiar |
| --- | ---: | ---: | ---: |
| Exact reading | 16 | 20 | 18 |
| Writing built on both targets | 16 | 20 | 18 |
| Writing built with correct input types | 10 | 15 | 13 |
| Writing passed every output | 2 | 4 | 6 |
| Writing passed outputs, types and names | 2 | 4 | 6 |
| Repair built on both targets | 2 | 0 | 0 |
| Repair passed all checks | 0 | 0 | 0 |
| Prompt tokens, all skills | 184,728 | 190,434 | 184,754 |
| Answer tokens, all skills | 46,132 | 50,897 | 50,065 |
| Sum of batch times in seconds | 1,164 | 1,244 | 1,201 |

The writing gains depend heavily on one model. All six successes with familiar APIs came from Qwen 1.5B. On `write-parts` it used `s.toLowerCase().startsWith("ax-")` correctly. With the original library it mixed methods and Blasto calls. On `write-seasons` only its current Blasto solution printed the two numbers on separate lines as requested. LFM2 700M lost its only successful program when the calls changed.

**Repair mostly measured following the edit rule.** Of 576 replies, 221 hit the token limit and 283 others failed the single-line format, often by returning a whole program. Only two of the remaining 72 built and both missed tests. The result cannot distinguish ability to debug with a less constrained interface. Reading also required exact output, so commentary counted against a prediction.

## Paired gains and losses

`lfm035` and `lfm070` are LFM2 350M and 700M. `qwen05` and `qwen15` are Qwen2.5-Coder Instruct 0.5B and 1.5B. `smol0135` and `smol036` are SmolLM2 Instruct 135M and 360M.

Each score counts complete successes. Each arrow shows tasks gained / lost.

| Model | Skill | Tasks | Current | Syntax | Familiar | Current → Syntax | Current → Familiar | Syntax → Familiar |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| lfm035 | read | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| lfm035 | write | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| lfm035 | repair | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| lfm070 | read | 32 | 1 | 3 | 0 | +2 / −0 | +0 / −1 | +0 / −3 |
| lfm070 | write | 32 | 0 | 1 | 0 | +1 / −0 | +0 / −0 | +0 / −1 |
| lfm070 | repair | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| qwen05 | read | 32 | 6 | 4 | 5 | +0 / −2 | +1 / −2 | +2 / −1 |
| qwen05 | write | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| qwen05 | repair | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| qwen15 | read | 32 | 9 | 12 | 13 | +3 / −0 | +5 / −1 | +2 / −1 |
| qwen15 | write | 32 | 2 | 3 | 6 | +3 / −2 | +5 / −1 | +3 / −0 |
| qwen15 | repair | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| smol0135 | read | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| smol0135 | write | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| smol0135 | repair | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| smol036 | read | 32 | 0 | 1 | 0 | +1 / −0 | +0 / −0 | +0 / −1 |
| smol036 | write | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |
| smol036 | repair | 32 | 0 | 0 | 0 | +0 / −0 | +0 / −0 | +0 / −0 |

## Evidence and limits

[Per-model metrics](study/metrics.csv) separate compilation, behavior, types, names, completion, time and tokens. [Reproduce the results](study/README.md) or inspect [the 1,728 saved replies and scores](study/records.jsonl) as data. The full summary command lists gained and lost task IDs for each metric.

We froze the tasks, settings and prompts before inference. All 288 authored solutions passed on Linux and WASI. All 96 buggy starters built and failed at least one case. Agent review covered 206 distinct source and translation pairs before isolated scoring. Every approved build had the same case pass/fail pattern across targets. A second scoring run from saved replies matched every record. Unsupported, truncated and invalid replies earned no credit.

The local run used the compiler from `8d1fbf5`, Rust 1.100.1, Node 24.22.3, Python 3.12.14 and llama.cpp b8076 with four CPU threads on a shared Xeon Platinum 8573C. Eight requests overlapped. Batch times include caching and some concurrent testing. Treat them as observations of this run. Token counts depend on the tokenizer. The prompts use equivalent examples with different spelling and lengths. We did no training and found no normalized reference matches in the checked local training sets. Pretraining exposure is unknown.

These are small, paired samples with one answer per prompt and many failures. They do not establish a general language preference, prove equivalent support for every valid solution or measure production performance. A useful next study would separate formatting from reasoning using fresh tasks and an editor that requests a replacement expression.
