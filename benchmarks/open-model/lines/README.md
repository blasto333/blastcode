# Can an assistant follow more than one printed line?

A locker tag should say `Locker 16` on the first line and `Tia` on the second. If an assistant gives only the locker number, the answer is incomplete. We tried one small change. Show a different program that prints two lines, with its answer, before asking about the locker.

[Choose a GitHub Actions recipe](../RECIPES.md) · [Train a reading adapter](FIT.md) · [Check the raw replies](evidence/)

## Six models, same questions

Each cell counts correct answers out of 24. A model answers each question once per setting. The 1,008 replies reuse the same 24 programs.

| Model | Public | Short | Example | Files | Files + list | Map | Map + list |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Qwen2.5-Coder 0.5B | 1 | 0 | 5 | 12 | 12 | 9 | 10 |
| Qwen2.5-Coder 1.5B | 2 | 2 | 14 | 18 | 18 | 19 | 19 |
| SmolLM2 360M | 0 | 1 | 0 | 5 | 5 | 2 | 6 |
| SmolLM2 1.7B | 2 | 7 | 8 | 9 | 10 | 3 | 8 |
| Llama 3.2 1B | 1 | 3 | 1 | 0 | 9 | 0 | 10 |
| Llama 3.2 3B | 7 | 1 | 13 | 21 | 21 | 23 | 23 |
| **Total out of 144** | **13** | **14** | **41** | **65** | **75** | **56** | **76** |

The first three columns test reading. Each question includes the source and the input values. The last four test file lookup. The model sees a description and four filenames without the source. Finding the right file and understanding it are separate skills.

- **Public** uses the frozen [llms.txt](../compact/llms.txt) plus the question. **Short** uses [short instructions](../contexts/focus.txt) and puts each input beside its name. Two things changed here.
- **Example** adds just the worked example below to Short. We check each character in the predicted answer, allowing one optional newline at the end. Getting the right number of lines earns no partial credit.
- **Files** shows names alone. **Map** adds the inputs and types for each file’s `main` from [the index](signatures.json). We check that `blasto map`, `--save` and `--check` agree before using the saved list. The model has no shell access.
- **List** makes the local model choose one of those four filenames by restricting what it can output. Both settings use the same visible question. We ignore whitespace around filenames. We never open model-supplied paths. A valid name can still point to the wrong program.

The [worked example](study.py) uses `Mia` and `7` as inputs.

```blasto
fn main(name: str, cups: u32) {
    print("Guest ", name);
    print("Cups ", cups)
}
```

```text
Guest Mia
Cups 7
```

**Try one example first for Qwen 1.5B and Llama 3B.** Adding the example to Short gained 32 answers and lost five across the six models. It helped four models and hurt SmolLM2 360M and Llama 1B. Only 41 of 144 answers were exact, although 104 had the right number of lines. The example setting used 28,836 input tokens and 2,580 output tokens in total, compared with 412,384 and 1,405 for Public. The shorter prompt alone saved more tokens but gained only one net answer.

**Offer a fixed list when choosing a file.** The map with free answers lost 15 correct choices and gained six against filenames alone. Restricting the answer to a listed filename gained 20 and lost none with the map. With the restriction in place, adding the map to filenames helped by only one net choice out of 144. Check the code even when the name looks right.

See [all scores](results.json) for tokens, median response times, answer format, unfinished replies and which comparisons gained and lost correct answers. The six menus each contain four files. Every position is correct six times. A random choice averages six correct answers. These short filenames can give useful clues on their own. A 12-file application is a different test. Timing includes prompt processing on shared CPUs and can benefit from reused prompt prefixes. Other jobs shared the machine, including training for part of the run. Use a dedicated machine before ranking speeds.

## Does training help?

We trained a [small add-on for Qwen 0.5B](FIT.md) on 177 practice examples with multiple printed lines. The [training log](evidence/training.txt) records 45 updates. One run used the original model. A second loaded the adapter. Each used the same questions, including 12 independent requests to write programs from scratch. These 144 replies reuse the reading questions above. The paired comparison has its own baseline.

**Reading improved with both guides. Writing stayed at zero complete programs.** Keep this adapter experimental.

| Reading guide | Base exact | Adapter exact | Gained | Lost | Total tokens, base → adapter |
| --- | ---: | ---: | ---: | ---: | ---: |
| Public | 1/24 | 4/24 | 3 | 0 | 66,337 → 66,359 |
| Short | 0/24 | 6/24 | 6 | 0 | 3,131 → 3,147 |

Each writing cell below shows the first reply followed by the result after one round of reviewed compiler edits. Each row covers 12 programs and 60 inputs.

| Model and writing guide | Built | Types | Names | Correct inputs | All five outputs | All checks | Total tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Base, public | 5 → 8 | 4 → 7 | 3 → 5 | 1 → 1 | 0 → 0 | 0 → 0 | 33,582 |
| Adapter, public | 3 → 6 | 3 → 6 | 3 → 5 | 0 → 0 | 0 → 0 | 0 → 0 | 33,583 |
| Base, four examples | 2 → 6 | 2 → 5 | 2 → 5 | 0 → 2 | 0 → 0 | 0 → 0 | 5,924 |
| Adapter, four examples | 4 → 8 | 3 → 6 | 3 → 6 | 0 → 2 | 0 → 0 | 0 → 0 | 5,792 |

Writing requests include the input names and types. They never contain the reference solution or any of the five test inputs and answers. A program passes the automatic checks when it builds, uses the requested names and types in order, passes any tests it includes and gives the right answer for all five cases on native Linux and WebAssembly (WASI). A compiler suggestion needs a separate review. An unchanged program keeps its first result. Read the requested helpers and loops yourself before counting a complete solution.

We reviewed 48 answers and 14 suggested copies. All 14 edits made a program compile. None made it solve the whole task. For example, a piano student should practice two minutes on day one and four on day two. The model added two minutes every day. Fixing the syntax left that mistake in place. Two inputs happened to pass. With [five replacement inputs per task](evidence/paired42.json), the same piano code passed zero. No program passed the behavior checks, so none qualified for full credit on the separate helper and loop requirements.

On the public guide, two fewer programs compiled after training. On the four-example guide, two more compiled. The reading improvement needs an independent repeat. For writing, test how to preserve the requested inputs, calculations and output lines before training a larger adapter.

[Full paired scores](evidence/paired.json) · [Replies by run](evidence/comparison/) · [Original observations](evidence/base-scores/) · [Adapter observations](evidence/adapter-scores/)

## Does giving a larger model the first line help?

We also asked untuned Qwen 1.5B to write the same 12 programs. The third prompt added the exact opening line for `main` to the four examples. Each number shows the first result and then the result after one reviewed compiler pass. We used both the original inputs and seed 42. Both sets produced the same counts on the same tasks.

| Writing guide | Built with the right names and types | Passed all automatic checks | Complete after source review | Input tokens | Output tokens |
| --- | ---: | ---: | ---: | ---: | ---: |
| Public | 5 → 6 | 5 → 6 | 4 → 5 | 33,037 | 1,025 |
| Four examples | 5 → 8 | 5 → 6 | 3 → 4 | 5,233 | 644 |
| Four examples plus the first line | 6 → 9 | 5 → 6 | 3 → 4 | 5,460 | 647 |

**The first line helped one more program compile.** It traded a working lift display for a working scoreboard after fixes. The complete count stayed at four. All three guides produced the correct age group for an audition but missed the request to write and call a helper. Only Public used a helper for pet sitting. Both loop tasks missed at least one output. One Public reply ran out of tokens and never went to the compiler.

The seven suggestions made seven more programs build. Three of those met every requirement. The public guide finished one program ahead of the four examples here. Test the helper requirement on fresh questions before recommending either guide. These 12 tasks are the same ones used above, so this is a model comparison on a small sample.

To repeat in **Benchmark Blasto models**, pick `qwen15`, suite `lines`, skill `write`, guide `all`, limit `all`, standard budget and one repeat. Review all writing replies and edits, then score with seeds `0` and `42` in separate runs. Review the loop and helper requirements separately. See the [saved replies](evidence/writing/answers.json), [source review](evidence/writing/review.json) and [results](evidence/writing/results.json). The [offline audit](writing.py) checks the request and review fingerprints, target outputs and scores.

## Run it in Actions

After merge, use **Check Blasto reading and file choices** on `main`. Start with `controls` for the handwritten examples. Pick a single model or `local-six` for the seven settings above. Each job saves a report and the raw answers for 14 days. PRs audit the saved results and map without making model calls.

For a new set of inputs, choose seed `42`. The workflow checks all 84 original inputs and then 60 more, five per writing task. Mondays at 06:37 UTC use a rotating seed. [The generator](extra_cases.py) calculates answers independently of the Blasto code. It repeats some boundary cases and cycles after 1,040 seeds. The extra inputs check the same rules. They do not add independent projects.

For writing, run **Benchmark Blasto models** with suite `lines`. Choose `paired` to compare the public guide with the [four writing examples](../contexts/cards.txt). This workflow's `all` option uses the earlier reading guide and writing header. Use **Check Blasto reading and file choices** for the specific two-line example above. Follow the [review and scoring steps](../compact/ACTIONS.md#review-and-score-writing). Score the same reviewed replies twice with seeds `0` and `42` for the original and replacement inputs. This takes no more model calls. Keep the two reports separate.

For training and a paired report, follow [the adapter recipe](../compact/ACTIONS.md#compare-writing-before-and-after-training). Keep both score runs on the same seed. These owner-only runs use CPU models. The general benchmark also offers hosted providers with explicit cost approval.

## Rebuild the reports offline

From the repository root using Python 3.12 or later, run these checks. They do not execute any replies.

```sh
set -eu
d=benchmarks/open-model/lines
python3 -IB -m unittest discover -s "$d" -p 'test_*.py'
python3 -IB "$d/results.py" "$d/evidence" | cmp - "$d/results.json"
python3 -IB "$d/writing.py" | cmp - "$d/evidence/writing/results.json"
python3 -IB "$d/compare_scores.py" "$d/evidence/comparison" "$d/evidence/base-scores" "$d/evidence/adapter-scores" | cmp - "$d/evidence/paired.json"
```

The [reading design](design.json) and [paired design](pair-design.json) check the exact prompts. The local score files use batch number `20261220`, independent of GitHub Actions run IDs. Use [the pinned models](../compact/models.json), llama.cpp b8076, temperature zero, seed 42, one slot and four CPU threads. We used a 4,096-token context with at most 64 tokens per reading or file answer and 384 for writing. Each request starts a fresh chat.

For a new run, use Linux x86-64 with the source compiler built using Rust 1.88.0, the `wasm32-wasip1` target, Node 22+, and bubblewrap with working user namespaces. The last two commands download and run the selected local model and report its scores.

```sh
set -eu
d=benchmarks/open-model/lines
out=$(mktemp -d)
python3 -IB "$d/index.py" target/release/blasto | cmp - "$d/signatures.json"
python3 -IB "$d/check.py" --blasto target/release/blasto | cmp - "$d/controls.jsonl"
python3 -IB "$d/check.py" --seed 42 --blasto target/release/blasto > "$out/extra.jsonl"
python3 -IB "$d/study.py" qwen15 "$out/qwen15.jsonl"
python3 -IB "$d/results.py" "$out" --model qwen15
```

After [training](FIT.md), run `python3 -IB "$d/paired.py" --adapter "$out/reader.gguf" --weights qwen05.gguf --out "$out/comparison"` with the paths from that run. Inspect each journal as text before using [replay_pair.py](replay_pair.py). Use `--help` for the required run number, reviewed digest, compiler and fresh output directory. Omit `--seed` to reproduce the original inputs, then repeat with `--seed 42` for the replacement set. Check each suggested edit before passing its own digest. Use [compare_scores.py](compare_scores.py) on those two final score directories as above.

## Add a new suite

1. Keep this snapshot unchanged. Pick a different everyday task. For example, a caller wants a shop to close exactly at 6. Write down what should happen at 5, 6 and 7 before asking a model.
2. Use [read.json](read.json) for source and predicted output, [find.json](find.json) for a lookup question and [write.json](write.json) for separate writing tasks with input types and five tests. Keep reading, writing and practice problems distinct. Use the [practice comparison](test_study.py) to catch similar code and check related ideas by hand.
3. Build a new suite in its own folder and give it a new name in [the selector](../compact/bench.py), [benchmark workflow](../../../.github/workflows/benchmark.yml) and tests. Save the prompts, models, labels, inputs and reference checks in a PR. Leave the original design and results intact.
4. Run the handwritten programs on both targets. Compare the old and proposed settings on the same unseen tasks before drawing conclusions. For a larger follow-up, use at least 32 new tasks per skill, three families and two sizes each. See the [experiment protocol](../EXPERIMENTS.md).
