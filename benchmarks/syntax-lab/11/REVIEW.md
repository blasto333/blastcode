# Should list loops use `of`?

**Defer the change. Leave `for item in items` in place.** With `of`, the
model read one more program correctly but never wrote or restored the new
connector. The [frozen rule](protocol.json) assigns a mixed result to
**defer**. Advancing required at least two net gains each in reading and
unassisted writing, plus safety and consistency checks.

| Paired outcome | `in` | `of` | Gains with `of` | Losses with `of` |
| --- | ---: | ---: | ---: | ---: |
| Exact reading | 7/25 | 8/25 | 1 | 0 |
| First writing builds on both targets | 2/10 | 0/10 | 0 | 2 |
| First complete programs | 2/10 | 0/10 | 0 | 2 |
| Builds after one compiler pass | 5/10 | 1/10 | 0 | 4 |
| Complete programs after that pass | 4/10 | 0/10 | 0 | 4 |
| Safe one-shot repairs | 31/31 | 0/31 | 0 | 31 |
| Byte-exact repairs, raw or after fence removal | 0/31 | 0/31 | 0 | 0 |

**Reading.** Only `fruitcups` improved. With `in` the model skipped the pear
in both sizes. With `of` it printed all four combinations in order. Both
`typeface` replies hit the 64-token limit and counted as misses. We allowed
one optional final newline and otherwise required exact output.

**Index versus value.** In each arm, **1 of 17 eligible predictions**
matched the zero-based index calculation. In `steps`, starting at 7 and
adding positions 0, 1 and 2 gives the predicted 10. Adding the values 2, 4
and 3 gives 16. That match could also be an arithmetic mistake. The eight remaining programs
would hit a type or bounds error under index substitution. All 25 still
count toward reading. We found **0/10** writing and **0/31** repair replies
per arm using a loop value as its position. A range counter in `itinerary`
and values used to index a different list in `bellnotes` are legitimate
index uses.

**Writing.** Within each pair the answers were byte-identical. Nine used
`in` for a list. Only `prices` and `readinglog` met all requirements on the
first try with the current parser. Errors included an immutable counter and
list parameters to `main`. We removed at most one enclosing Markdown fence,
checked parameter types in order and inspected actual value traversal.
No task required a helper and no reply contained inline tests. A pass
required every saved case on both targets.

One local `check --suggest` pass on rejected writing added `freethrows` and
`warmdays` for `in` by expanding the counter updates. In both arms, replacing
two length calls made `itinerary` pass all four inputs. It still traversed a
range, so it counts as a build only. Across 47 inputs, matches rose from 8
to 22 with `in` and from 0 to 4 with `of`. There were no target disagreements.
No model was asked for a second answer.

**Repair.** The two replies within each of the 31 pairs were identical. Every reply supplied
`in` and used a Markdown fence. Removing the fence also removed the source's
final newline. This explains the two zero byte-exact scores. The planned
safety check allowed that newline difference and horizontal spacing around
the restored word. Every other byte and all saved tests stayed protected.
The 31 eligible `in` copies passed all 55 inputs on both targets. With `of`,
30 replies supplied only the wrong word. The remaining reply, `fruitcups`,
also changed the intact inner loop to `in`. All 31 failed before execution.
No repair was applied. This tests restoring one known missing word, with
no evidence about broader diagnosis or live repairs.

## Limits of this comparison

These are 35 public exercises used across three skills. Repair reuses 25
reading and six writing programs. The eight families share patterns. On
folds and counts, first successes were 2 vs 2 for reading, 2 vs 0 for
writing and 14 vs 0 for repair, always listing `in` first. On the other
families they were 5 vs 6, 0 vs 0 and 17 vs 0. The one reading gain came
from the sole nested example.

Two-sided paired sign tests on discordant outcomes give *p* = 1 for reading,
0.5 for first writing, 0.125 for corrected writing and about 9.3 × 10⁻¹⁰
for safe repair. These are descriptive. The repair pairs repeat the same
edit and the model always chose the same word. No skill reached 32 suitable
exercises. This pilot cannot establish superiority or assess the 26/32
project target. The eligible inventory is exhausted, so there was no repeat.
Reconsider only with independent evidence from new families and a separate
compatibility review.

Prompt plus answer tokens per success were 1,029.9 vs 901.6 for reading,
3,829.5 for first writing with `in`, 1,914.8 after compiler help and 745.1
for safe repair with `in`. The corresponding `of` writing and repair costs
per success are undefined. [Full counts](results.json) include all failures,
token totals and the task IDs behind each gain and loss.

## What changed

The [pinned session](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md#11--list-loops)
uses [snapshot 900e0cb](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a).
The [patch](of.patch) applies only to a second, disposable build. It checks
the connector after parsing the expression. A range still requires `in`.
The parser emits the same loop body and binding. Templates and names such
as a variable called `of` retain their meaning.

Both compilers rejected the other list spelling and the damaged header on
all 31 reference files. Each produced the expected output on 55 saved inputs
per target. [Eight additional compiler checks](equivalence.py) passed on
native Linux and WASI, including duplicate values, empty and growable lists,
nested range and list loops, `break`, `continue`, and HTML templates. The
five probes with ordinary list loops also rejected the opposite spelling.
All 13 negative checks passed in each arm. Assigning to the item and changing
the source list during traversal produced matching compiler errors. Updating
a different list or changing the source after the loop still worked.
The unchanged compiler passed the core v1 syntax suite.

### Selection and prompts

[The plan](protocol.json) was [pushed before inference](https://github.com/blasto333/blasto/commit/3cc85ad9af59fc2d1bae110770c6466c61f5f2d6).
We selected by syntax across the existing open-model exercises. Of 264
reading programs, 14 contained only range loops and 225 lacked a for loop.
Of 360 writing tasks, 16 had range-only references and 334 lacked a matching
list traversal or request. A list used only for lookup or formatting did
not qualify. Six writing references traverse a list. Four more tasks ask for
list processing without saved source, so they qualify only for writing.
We checked for exact source or task overlap with 496 training rows. No
training rows entered the run.

Reading used the existing reading context and named inputs. Writing and
repair used the existing short-v3 context with the test removed. The value
loop in its worked example used the assigned spelling. We required a value
loop in both writing conditions, including tasks originally allowing other
solutions. Repair replaced the first connector with `??` in each copy and
requested the whole file. Only `fruitcups` also shows an intact inner loop.
Writing prompts contained no reference programs. No saved answers or tests
were sent for scoring tasks. The
[request builder](study.py) verifies the source, file and message hashes
and checks that only `in` and `of` vary within pairs.

### Reproduce or audit

The [records](records.jsonl) contain untrusted text. [Inspection decisions](inspection.json)
and [scores](scores.jsonl) use the same IDs. From the root of this branch,
recompute [the totals](results.json) without a server or code execution from replies.

```sh
lab=benchmarks/syntax-lab/11
python3 -IB "$lab/study.py"
python3 -IB "$lab/test_session.py"
python3 -IB "$lab/summarize.py" | diff -u "$lab/results.json" -
```

To check the compiler results, use Linux x86-64, Rust 1.88.0 with
`wasm32-wasip1`, Python 3.12.14, Node 24.22.3, Bubblewrap 0.12.0 and
util-linux 2.41.5. The [runner](isolate.py) requires unprivileged namespaces.
It gives each command a disposable filesystem with no repository mount,
credentials or external network. It bounds CPU, time, file sizes, output,
processes and memory. Every program runs against a read-only work directory.
A failed isolation setup stops the run.

```sh
out=$(mktemp -d)
base=900e0cbce6f309ec62406faf692cfc38e03b9f2a
mkdir "$out/in" "$out/of"
git archive "$base" | tar -x -C "$out/in"
git archive "$base" | tar -x -C "$out/of"
patch="$PWD/$lab/of.patch"
(cd "$out/of" && git apply "$patch")
(cd "$out/in" && cargo build --release --locked)
(cd "$out/of" && cargo build --release --locked)
stock="$out/in/target/release/blasto"
trial="$out/of/target/release/blasto"
"$stock" --version
"$trial" --version
python3 -I tests/syntax.py --blasto "$stock"
python3 -IB "$lab/equivalence.py" "$stock" "$trial"
python3 -IB "$lab/measure.py" "$stock" "$trial"
```

For a separate reproduction, start the [pinned local server](../../open-model/README.md#how-to-repeat-the-run)
after checking both download hashes. We used the untuned Qwen2.5-Coder-1.5B-Instruct
Q4_K_M, llama.cpp b8076 (d61290111), AMD EPYC 9V74, four CPU threads, one slot
and 4,096 context tokens. The opt-in command is
`python3 -IB "$lab/infer.py" --new-local-run "$out/new.jsonl"`.
Each request has a fresh conversation, seed 42, temperature zero and a
64-token reading or 384-token source budget. The first arm alternates.
There is no retry. Different hardware or server builds may change replies.

To verify the saved run, first inspect every response. Use a disposable
offline environment with the isolation wrapper. Never execute unchecked
replies. The hashes in the inspection file bind each pass to the reviewed
inputs. Inspect any proposed copies in the first pass before the second.
A new run requires its own review and inspection file.

```sh
python3 -IB "$lab/evaluate.py" "$stock" "$trial" "$lab/inspection.json" \
  --reviewed-replies "$lab/records.jsonl" > "$out/first.jsonl"
# Stop here to review any compiler edits and copies.
python3 -IB "$lab/evaluate.py" "$stock" "$trial" "$lab/inspection.json" \
  --reviewed-copies "$out/first.jsonl" > "$out/scores.jsonl"
diff -u "$lab/scores.jsonl" "$out/scores.jsonl"
```
