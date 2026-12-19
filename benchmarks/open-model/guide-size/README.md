# Compare Blasto agent guides offline

Which guide shows how to use a helper? How much space does it take?
The [four examples](../contexts/cards.txt) fit in 1,214 bytes. One shows a
helper. The [short writing guide](../contexts/short-v3.txt) uses 2,095 bytes
and also shows a loop and an inline test.

Run this from the repository root with Python 3.9 or later. It uses only
the standard library. It calls no model, runs no examples and needs no network.

```sh
bench=benchmarks/open-model
python3 -I "$bench/guide-size/guide_size.py" "$bench/contexts/cards.txt" "$bench/contexts/short-v3.txt"
```

The first table compares the files. The second shows saved prompt totals.
For example, these rows come from [the same 32 writing requests](../CARDS.md)
with `qwen2.5-coder-1.5b-instruct` in [cards-results.json](../cards-results.json).

| Guide | Bytes | Lines | Examples | Run | Prompt tokens across 32 requests |
| --- | ---: | ---: | ---: | --- | ---: |
| cards.txt | 1,214 | 42 | 4 | write-cards | 13,713 |
| short-v3.txt | 2,095 | 43 | 2 | write-short | 21,937 |

**Each total covers the full prompts, including the requests.** It cannot
tell you how many tokens the guide alone takes. Compare runs with the same
model, tasks and prompt format. A smaller file alone says nothing about
how often a model gets the answer right.

## Try other guides

Omit the paths to compare all [saved guides](../contexts/), including the
[text](../contexts/text-v2.txt) and [reading](../contexts/reading.txt) guides
and earlier public snapshots. Pass any local UTF-8 files to try a draft.
Use `--json` for a list sorted by byte size with each file's SHA-256 and runs.

```sh
python3 -I benchmarks/open-model/guide-size/guide_size.py
python3 -I benchmarks/open-model/guide-size/guide_size.py --json
```

## What counts

- **Bytes** include line endings. **Lines** include blank lines and a final
  line without a newline.
- **Examples** count closed `blasto` fences containing a `fn main` declaration
  and the reading guide's plain `Example:` paragraphs with a program, inputs and
  `Output:`. A helper and its main program count together. **Outputs** count
  separate `output` fences and reading answers. **Snippets** count single code
  bullets under “Library examples” in [short-builtins.txt](../contexts/short-builtins.txt).
- The last columns count examples showing a `text.*` call, at least two
  `print` calls, `if`, a `for` or `while` loop, a helper declaration or a
  `test` line. A helper may have a name like `total` or `cart.total`.
  Each example counts once per column. The scan skips prose,
  inline hints, line comments and quoted strings. It checks patterns in the
  guide formats above and does not check syntax or behavior.
- **Prompt tokens** come directly from nonnegative integer `prompt_tokens`
  fields in `*-results.json`, [results.json](../results.json),
  [compiler-trial.json](../compiler-trial.json), [text-trial.json](../text-trial.json)
  and [text-adapter.json](../text-adapter.json). Each row needs a model, a run
  and a SHA-256 match on the exact guide bytes. A changed file with no match
  shows `unavailable` and an empty `runs` list in JSON. There is no estimate.
- **Tasks** shows the recorded count when available (`-` or JSON `null` otherwise).
  Compiler rechecks of saved replies are skipped. The print study has only
  before and after scores, so the table uses the before scores. Different
  studies can reuse prompts. Don't add rows together.

## Check the report

The [tests](test_guide_size.py) compare totals with the recorded usage in
saved replies and check how the tool handles edits and missing counts.

```sh
python3 -I -m unittest discover -s benchmarks/open-model/guide-size
```
