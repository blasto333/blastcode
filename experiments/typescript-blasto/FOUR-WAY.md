# How much did the frontend matter?

**Five more programs worked when we changed only the frontend.** With the exact same model replies, seven more built and five more passed every test. None regressed. All five gains came from Qwen2.5-Coder 1.5B, which rose from 6 to 11 complete programs out of 32. These are known problems used to develop the extension. Try new tasks before drawing conclusions about general performance.

Standard TypeScript accepted many more files. **94** of 192 writing replies passed static checking, but only **31** of those had the requested entry point with explicit types and names. We never emitted or ran JavaScript, so the number of working TypeScript programs is unknown.

## Same tasks, six models

Each skill has 192 attempts per column. The original and expanded dialects both use familiar APIs. Expanded replays the same replies, so its reading and generation figures necessarily match the original dialect's.

| Measure | Current Blasto | TS-style Blasto | TypeScript | Expanded TS-style Blasto |
| --- | ---: | ---: | ---: | ---: |
| Exact reading predictions | 16 | 18 | 20 | 18 |
| Writing passed static checks | 16 | 18 | 94 | 25 |
| Writing also matched input types | 10 | 13 | 34 | 20 |
| Writing matched the full signature | 8 | 12 | 31 | 19 |
| Writing built on Linux and WASI | 16 | 18 | — | 25 |
| Writing passed all output tests | 2 | 6 | — | 11 |
| Writing passed outputs and signature | 2 | 6 | — | 11 |
| Repairs passed static checks and signature | 2 | 0 | 10 | 0 |
| Repairs passed output tests | 0 | 0 | — | 0 |
| Prompt tokens, all skills | 184,728 | 184,754 | 188,278 | reused |
| Answer tokens, all skills | 46,132 | 50,065 | 49,782 | reused |
| Batch seconds, all skills | 1,164 | 1,201 | 1,155 | reused |

A dash means unmeasured. A TypeScript file can pass without `main`. The signature check requires the ordered input names and types plus an explicit `void` result in the TypeScript spellings. TypeScript uses `number`, so it does not check Blasto's integer widths or overflow rules. Generation time includes prompt caching, eight overlapping requests and shared CPU load. The TypeScript requests ran later in a separate session. Small timing differences are inconclusive.

## Where the gains came from

- `write-green` returned a different string in each branch. `write-stamp` used a template string.
- `write-heats` and `write-rungs` printed from a void helper. `write-valve` reused helper names as parameters.
- Two newly accepted programs still failed. `write-altitude` ignored the starting height. `write-games` calculated both values correctly but printed them on one line instead of two.

**Static repair acceptance was misleading.** In all ten accepted TypeScript repairs, the replacement removed a print call and left a standalone expression. For example, `repair-switch` replaced `console.log(first || second);` with `true`. The compiler accepts that expression. We inspected these lines as text. No TypeScript behavior was scored. The same one-line limit still disqualified whole-program replies.

## Results by model

Writing counts below require a static check and matching signature, so all four columns can be compared. Each cell shows the score out of 32, followed by tasks gained and lost relative to current Blasto. Gains and losses are paired by task.

| Model | Current | TS-style | TypeScript | Expanded |
| --- | ---: | ---: | ---: | ---: |
| SmolLM2 135M | 0 | 0 (+0/−0) | 0 (+0/−0) | 0 (+0/−0) |
| SmolLM2 360M | 0 | 0 (+0/−0) | 0 (+0/−0) | 0 (+0/−0) |
| LFM2 350M | 0 | 0 (+0/−0) | 1 (+1/−0) | 0 (+0/−0) |
| LFM2 700M | 0 | 1 (+1/−0) | 3 (+3/−0) | 1 (+1/−0) |
| Qwen2.5-Coder 0.5B | 0 | 0 (+0/−0) | 3 (+3/−0) | 0 (+0/−0) |
| Qwen2.5-Coder 1.5B | 8 | 11 (+7/−4) | 24 (+17/−1) | 18 (+12/−2) |

For Qwen 1.5B, reading scores were 9, 13, 14 and 13. Its expanded programs gained ten complete writing tasks over current Blasto and lost one. On the smaller Qwen, reading fell from 6 to 5 in all three alternatives. Neither SmolLM2 size made a correct reading prediction in these four conditions.

[Per-model scores and costs](study/four-way.csv) · [Commands, records and all paired task IDs](study/FOUR-WAY.md) · [Original syntax and API comparison](REPORT.md)

The 96 frozen problems have 271 input cases. We collected 576 new local TypeScript replies and rechecked the original current and familiar replies, reviewing source and translations before isolated Linux and WASI runs. The TypeScript control adapts integer division, output formatting and the accented example to preserve the problems. Its language name, types and examples differ, so a gap with Blasto cannot be attributed to syntax alone.
