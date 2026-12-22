# Will the same guide work on new programs?

> Historical study using earlier syntax. See the [current language comparison](typescript/) and [current examples](evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

A desk card should show a name, three dashes and the name again. The compiler helped Qwen trim the name. The program then ran, but it printed five dashes. Only a test caught the difference.

**Give the model a short example and check the output.** On 32 new requests, each guide produced eight working programs on the first try. One pass of compiler suggestions brought that to 11–14 without asking the model again.

## What held up

We repeated the [previous experiment](FOCUS.md) with the same model, guides and reading adapter on [32 new reading exercises](fresh-reading-v2/) and [32 new writing requests](fresh-writing-v2/). Each round has different programs. The second writing set includes loops, so compare approaches within a round.

| Correct out of 32 | First set | Second set |
| --- | ---: | ---: |
| Read with the archived public guide | 7 | 6 |
| Read with named inputs and examples | 19 | 10 |
| Read with named inputs and short instructions | 12 | 9 |
| Read with the same short instructions and LoRA | 15 | 12 |
| Write with the public guide, before and after compiler help | 16 → 19 | 8 → 14 |
| Write with four examples | 22 → 23 | 8 → 11 |
| Write with revised examples | 21 → 22 | 8 → 13 |

LoRA is a small set of extra model weights. It helped the same short reading prompt by three answers in each round. On the second set it gained four answers and lost one. The fuller reading guide won the first round, the adapter won the second. **Keep LoRA optional.** We want at least 26 correct out of 32 on each skill on repeated new sets.

## Reading the second set

We asked the model to predict the exact output. It never ran the programs. Each group has eight questions. We allow one optional final newline.

| Guide | Words | Choices | Helpers | Loops | Correct | Prompt tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Public guide](contexts/compose-public.txt), inputs in order | 2 | 4 | 0 | 0 | 6 | 84,302 | 364 |
| [Examples](contexts/reading.txt), named inputs | 3 | 3 | 2 | 2 | 10 | 9,007 | 275 |
| [Short instructions](contexts/focus.txt), named inputs | 3 | 4 | 2 | 0 | 9 | 3,823 | 320 |
| Same instructions with LoRA | 3 | 4 | 3 | 2 | 12 | 3,823 | 341 |

Only the last two rows isolate the effect of the adapter. The first two rows also change how we show inputs. We reused the first round's adapter trained on 576 verified pairs from 192 other programs. We kept these exercises out of training.

## Writing the second set

All writing runs used the **untuned** model. We gave it only the guide and request. Each answer faced five hidden inputs. An input counts once if both the native Linux program and its WebAssembly build with WASI produced exactly the expected output.

| Guide | Built /32 | Inputs /160 | All outputs /32 | Complete /32 | Prompt tokens | Answer tokens |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Public guide | 15 → 22 | 47 → 77 | 9 → 15 | 8 → 14 | 84,470 | 2,184 |
| [Four examples](contexts/cards.txt) | 17 → 20 | 45 → 60 | 8 → 11 | 8 → 11 | 14,166 | 1,563 |
| [Revised examples](contexts/focus-write.txt) | 17 → 22 | 48 → 73 | 9 → 14 | 8 → 13 | 13,686 | 1,605 |

The two shorter guides used about 83% and 84% fewer prompt tokens. The public guide won after compiler help on this set. No guide won both rounds.

A complete answer must finish, take the right types in order, pass all inputs and pass any tests it includes. We also [checked 16 distinct answers](fresh-v2-review.json) to make sure the loop did the requested work or `main` called the requested pure helper. We allow different local parameter names. One public answer failed its own test. One revised answer skipped a required helper.

| Guide | Formatting /8 | Choices /8 | Loops /8 | Helpers /8 |
| --- | ---: | ---: | ---: | ---: |
| Public guide | 0 → 1 | 5 → 5 | 1 → 4 | 2 → 4 |
| Four examples | 0 → 1 | 5 → 5 | 1 → 3 | 2 → 2 |
| Revised examples | 0 → 1 | 6 → 6 | 1 → 3 | 1 → 3 |

None of the 24 first answers on formatting passed. Next, test whether showing an example of the desired layout helps preserve punctuation. Use new tasks for that test. Keep the earlier answers here for comparison.

## Check the saved results

From the repository root with Python 3.12, run these commands offline. They reconstruct the prompts and scores from [224 replies](fresh-v2-records.jsonl), [review decisions](fresh-v2-review.json) and saved test results. They never run generated code or call a model.

```bash
set -e
b=benchmarks/open-model
work=$(mktemp -d)
python3 -B "$b/test_fresh_v2.py"
python3 -B "$b/labels_records.py" --fresh-v2 unpack "$b/fresh-v2-records.jsonl" "$work/replies"
python3 -B "$b/cards_summary.py" --fresh-v2 "$work/replies" > "$work/report.json"
diff -u "$b/fresh-v2-results.json" "$work/report.json"
```

The [report](fresh-v2-results.json) includes which answers improved and which got worse. This audit uses saved execution results and run labels. It cannot prove which weights ran or independently confirm program behavior.

## Repeat the experiment

We used Qwen2.5-Coder-1.5B-Instruct Q4_K_M on CPU, llama.cpp b8076, temperature 0, seed 42, one reply per prompt, 4,096 context tokens and caps of 64 reading and 384 writing tokens. The public baseline is the [archived guide](contexts/compose-public.txt) from the first set. The adapter and [compiler](https://github.com/blastoinc/blasto/commit/3dc667b3c822b739bb5e9be66f89d56e533d94a6) stayed fixed.

Use the [first run instructions](FOCUS.md#train-and-repeat-locally) including the isolation and review steps. Keep `train.py --focus` if rebuilding the original adapter. For the new reference check, generation, correction, scoring and summary commands replace `--focus` with `--fresh-v2`. Compare against `fresh-v2-results.json`. Review each new loop and helper before marking any answer complete.

We checked the 32 reference predictions and all 160 writing inputs on both targets. We inspected 96 writing replies and 15 edited copies before scoring. Repeating the compiler checks reproduced all six writing score files. Repeating the same tests increases confidence in the records. It adds no new tasks to the sample.
