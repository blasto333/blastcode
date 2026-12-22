# What helped a small model read and write Blasto?

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

Give the model a short guide for the job. When asking what code prints, put each input next to its name. When asking for text code, check the answer and review the compiler's suggestions on a copy.

One example explains the reading change. A gardener has four trays of six plants and three loose plants. With the public guide and inputs in order, the model predicted `18`. With the reading guide and `trays = 4` and `loose = 3` below the program, it predicted the right answer, `27`.

These are early results for **one untuned model**. Even the best setup missed 17 reading questions and 23 writing requests. Keep running the tests.

## Reading 32 new programs

Each group has eight programs. A hit requires the exact printed lines, allowing a single final newline. A reply cut off by the token limit counts as a miss. This happened on `garland` with the public guide.

| Guide and question | Basics | Branches | Lists | Helpers | Exact | Input tokens | Reply tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide, inputs in order | 1 | 2 | 1 | 0 | 4/32 | 79,203 | 195 |
| Reading guide, inputs in order | 3 | 3 | 1 | 0 | 7/32 | 9,603 | 125 |
| Reading guide, named inputs | 4 | 4 | 3 | 4 | 15/32 | 8,802 | 123 |

The final setup used 89% fewer input tokens than the first and kept every previously correct answer. It changed the question wording and order as well as the input labels. We cannot attribute all eight additional hits over the second setup to labels alone. [Prepare those messages locally](../../docs/language/cli.md#ask-what-a-program-prints) with `doc --read-prompt`.

## Writing 32 new text programs

Each program has five inputs. The groups cover joining text, decisions, changing text and combining steps. We checked each case on Linux and WebAssembly with WASI. Both targets agreed on which cases passed. Each input counts once.

| Guide | Suggestions | Compiled /32 | Cases /160 | All outputs /32 | Also correct types /32 | Input tokens | Reply tokens |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Public | None | 11 | 10 | 2 | 2 | 78,700 | 1,482 |
| Public | Earlier compiler | 12 | 10 | 2 | 2 | 0 extra | 0 extra |
| Public | New compiler | 17 | 33 | 6 | 6 | 0 extra | 0 extra |
| Text | None | 9 | 39 | 6 | 6 | 15,308 | 1,525 |
| Text | Earlier compiler | 9 | 39 | 6 | 6 | 0 extra | 0 extra |
| Text | New compiler | 14 | 58 | 9 | 9 | 0 extra | 0 extra |

The text guide produced fewer programs that compiled and more that worked. With the new compiler, 4 of 6 edited public-guide answers and 3 of 5 edited text-guide answers became complete solutions. The earlier compiler changed one public-guide answer without fixing its behavior. We applied each compiler once to a separate copy of the same first answer. No model retries. No edits to programs that already compiled. These requests have no separate inline test requirement.

**One regression matters.** With new suggestions enabled, switching from the public guide to the text guide gained `contact`, `duet`, `pantry` and `receipt` but lost `forecast`. The request asked for lowercase `rain`. The model converted the forecast to lowercase first, so `Rain` got an umbrella instead of a hat. A compiler can accept both versions. That is why the examples include both inputs.

## What we controlled

- The [reading programs](paired-reading.json) and [writing requests](paired-writing.json) came from separate authors. Before generation we replaced seven overlapping writing requests and revised one of those again. The guides and suggestion rules were fixed before inspecting the tasks. The scripts check for duplicate source across the reference and training sets. Similar operations still appear in guides and earlier training examples. Keep these public evaluation tasks out of future training and use new ones for the next comparison.
- The baseline received only [the public llms.txt at a02ea87](contexts/paired-llms.txt) and the task. The alternatives used the [reading](contexts/reading.txt) or [text](contexts/text.txt) guide. No reference answer, hidden cases, model tools or extra messages were supplied. The writing question stayed identical.
- We used Qwen2.5-Coder-1.5B-Instruct Q4_K_M on a Linux CPU, llama.cpp b8076, four threads, one slot, 4,096 tokens of context, temperature zero and seed 42. The server reported the token totals above. There were 160 direct answers and 128 copies for compiler comparisons. No adapter was loaded. The [earlier LoRA study](EXPERIMENTS.md#text-adapter) measured different tasks.
- [Saved counts and changes by task](paired-results.json) include guide and suite hashes. The summary checks prompts, scores, reply identifiers and recorded edits for consistency. Run the tests again to check behavior. A matching summary alone cannot establish the origin of a reply.

## Repeat the comparison

From the repository root on Linux, use Python 3.12, Node, Rust with the `wasm32-wasip1` target and the [pinned model and server command](README.md#how-to-repeat-the-run). Use this checkout for the scripts and scoring compiler. Build [a02ea87](https://github.com/blastoinc/blasto/tree/a02ea877288e9317be97c50e85e58c4d4a667860) separately and set `old` to the absolute path to that Blasto binary. Use Bash. Keep the model server local and out of public CI.

```bash
set -e
bench=benchmarks/open-model
out=$(mktemp -d)
model=qwen2.5-coder-1.5b-instruct
cli=target/release/blasto
cargo build --release --locked
python3 -I "$bench/verify_data.py" --blasto "$cli"
for key in baseline guide named; do
  guide="$bench/contexts/reading.txt"
  flags=()
  if test "$key" = baseline; then guide="$bench/contexts/paired-llms.txt"; fi
  if test "$key" = named; then flags=(--bind); fi
  python3 -I "$bench/generate.py" --model "$model" --read --paired "${flags[@]}" \
    --context "$guide" --out "$out/read-$key"
  python3 -I "$bench/read_score.py" --paired "$out/read-$key" > "$out/read-$key.json"
done
for key in baseline guide; do
  guide="$bench/contexts/text.txt"
  if test "$key" = baseline; then guide="$bench/contexts/paired-llms.txt"; fi
  python3 -I "$bench/generate.py" --model "$model" --paired \
    --context "$guide" --out "$out/write-$key"
done
```

Stop the server. Review all generated writing replies before giving them to a compiler. Use an isolated, offline environment without credentials. The next commands create new directories and leave original answers alone.

```bash
test -x "$old"
for key in baseline guide; do
  original="$out/write-$key"
  python3 -B "$bench/correct.py" --blasto "$old" --paired --suggest \
    --reviewed "$original" --out "$original-before"
  python3 -B "$bench/correct.py" --blasto "$cli" --paired --suggest \
    --reviewed "$original" --out "$original-after"
done
```

Review the edited copies too. Only then score the six writing runs. The final command also checks that the CLI recreates both named messages on all 32 reading programs. Compare your summary with `paired-results.json` and report differences. Hardware and runtime changes can affect generation.

```bash
for key in baseline guide; do
  for suffix in '' -before -after; do
    run="$out/write-$key$suffix"
    python3 -I "$bench/score.py" --blasto "$cli" --paired --reviewed "$run" > "$run.json"
  done
done
python3 -B "$bench/paired_summary.py" --blasto "$cli" "$out" > "$out/summary.json"
diff -u "$bench/paired-results.json" "$out/summary.json"
```
