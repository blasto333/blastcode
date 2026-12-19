# Session 08 · Should an if condition need parentheses?

**First measurement.** Qwen predicted the exact output for 16 of 32 programs with either spelling. The two sets of correct predictions differed. Writing and repair are still in progress.

| Reading | Bare | Parenthesized |
| --- | ---: | ---: |
| Exact predictions | 16/32 | 16/32 |
| Prompt tokens | 9,199 | 9,281 |
| Answer tokens | 151 | 158 |
| Total tokens per success | 584.38 | 589.94 |

Both got 15 right and missed 15. With parentheses the model preserved both output labels in `pancakes` but predicted $21 in `matinee`, where the answer was $12. Both capitalized `mint` in the nested `sundae` program. Only the bare prediction chose the right topping, Fudge. The scoring rule counts the entire output.

The [frozen plan](protocol.json) uses the [session 08 protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) and compiler and exercises at `900e0cb`. Both versions of each reading reference passed on native Linux and WASI. Predictions came from one independent local request per spelling. These are public exercises. The two-sided exact paired test gives p = 1, and the descriptive 95% Wilson interval is 34–66% for each spelling.

[Reading replies](primary/read.jsonl) · [Counts](results.json) · [Frozen requests](study.py)

Run these checks from the repository root without a model.

```sh
lab=benchmarks/syntax-lab/08
python3 -I "$lab/study.py"
python3 -I -m unittest discover -s "$lab"
python3 -I "$lab/summarize.py" primary "$lab/primary" --reading-only
```
