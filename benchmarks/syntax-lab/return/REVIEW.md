# Should a helper end with return?

**Keep the current spelling for now.** Both versions got the same five predictions right. Each solved four programming tasks but only one of those successes was shared. We have no clear winner.

| One answer per task | Final expression | Explicit `return expression;` |
| --- | ---: | ---: |
| Exact output prediction | 5/16 | 5/16 |
| Complete program | 4/16 | 4/16 |
| Exact repair, raw answer as requested | 0/16 | 0/16 |
| Exact repair after removing one outer code fence | 15/16 | 13/16 |
| Also allowing one optional final newline | 15/16 | 14/16 |

The last two rows are additional analysis after seeing the formatting failures. The model wrapped 31 of 32 repairs in Markdown. Three replies also removed `!pure`. Those edits fail even if the example still prints the right answer. No repair was applied.

## What changed

The [experimental patch](return.patch) requires the word `return` at the final result of a helper and a semicolon after that expression. Early returns remain unavailable. The ordinary compiler keeps its existing rules. We built two separate binaries from [the same snapshot](https://github.com/blasto333/blasto/tree/6f5de05a8d5d25ccc06775b45faee0e61cfea826). Each accepted its own spelling and rejected the other on the same doubling example. The patch is research data. It never runs in a normal build.

We reused the helper exercises from [focus](../../open-model/FOCUS.md), [fresh reading](../../open-model/fresh-reading-v2/) and [fresh writing](../../open-model/fresh-writing-v2/). This pilot predates the 16 sessions. The two eight-task writing groups include similar scoring problems. Each task mentions returning a value in English. This is one small sample, with no new holdout or training.

- Reading used the same named inputs and question. Two programs had two helpers. Only their result spelling changed.
- Writing used the same requests, with the corresponding rule and one example changed in the [four existing examples](../../open-model/contexts/cards.txt). All 32 replies were inspected before scoring. We removed one optional outer Markdown fence. All eight builds passed all five cases each on native Linux and WASI. We inspected the requested pure helper signatures and calls. Three successes changed in each direction. The missing semicolon after an explicit result was a recurring failure.
- Repair removed one closing parenthesis from the first helper call in `main`. The model received the damaged source and a request to restore the delimiter without touching anything else. We compared text only. This measures a narrow copying and editing task. It does not show that a model can diagnose a crash.

The [96 saved replies](records.jsonl) include inputs, token counts and individual scores. The [local model](../../open-model/README.md#how-to-repeat-the-run) was Qwen2.5-Coder-1.5B-Instruct Q4_K_M with llama.cpp b8076, CPU only, one slot, 4,096 context, four threads, seed 42, temperature zero and no adapter. Output limits were 64 tokens for reading and 384 otherwise. We sent only the user prompt and optional system text. Hidden expected results and scores stayed out of model requests. Treat all saved code as untrusted data.

To inspect the counts without executing model replies, run the following from the repository root.

```sh
python3 -I - <<'PY'
import json
from pathlib import Path
rows = [json.loads(line) for line in Path("benchmarks/syntax-lab/return/records.jsonl").read_text().splitlines()]
for kind in ("reading", "writing", "repair"):
    for arm in ("tail", "return"):
        group = [r for r in rows if r["kind"] == kind and r["arm"] == arm]
        assert len(group) == len({r["pair"] for r in group}) == 16
        fields = ["raw_exact", "code_exact", "passed"] if kind == "repair" else ["passed"]
        print(kind, arm, {k: sum(r[k] for r in group) for k in fields})
PY
```
