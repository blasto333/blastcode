# Function keyword experiment

Session 03 compares `fn` with `function` in existing Blasto programs. The adapter changes declaration tokens and preserves every other byte. Both conditions use the same pinned compiler through the adapter. The measured outcome includes whether a reply uses the required spelling and whether it adds unrelated JavaScript forms.

The plan selects 32 reading, 32 writing and 32 repair exercises by their existing evaluation suites before inference. Each suite has four groups of eight. The repair asks the model to fix a damaged print call on one line of a temporary copy. Each model request is independent. Saved checks stay with the scorer.

See [the frozen protocol](protocol.json) for exercise IDs, source and request digests, scoring, and the decision rule. It follows the [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) and uses compiler and data commit `900e0cbce6f309ec62406faf692cfc38e03b9f2a`.

## First measurements

On 32 paired reading exercises, `fn` got 5 exact predictions and `function` got 6. `function` gained `crosswalk` and `archery` and lost `wordends`. Neither arm produced an unrelated JavaScript form in its reading replies. Each arm had two token-limit stops, which count as failures.

The [reading replies](reading-replies.jsonl) and [scores](results.json) include the frozen request hashes and token counts. Writing, safe repair and the overall decision are pending.
