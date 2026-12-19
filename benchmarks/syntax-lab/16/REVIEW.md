# Keep Blasto unchanged and defer claims of an advantage

Qwen predicted more outputs correctly in Blasto than in the other languages. It still missed 24 of the 32. On writing, only five Blasto programs met all requirements. The same model solved at least 22 problems in each other language. The gap persisted on the separate loop and helper block.

This is a baseline for one model with matched examples. It does not isolate syntax from the model's familiarity with each language. The [frozen rule](protocol.json) requires at least 26/32 each on reading and writing to advance, plus paired support across skills in both blocks. Neither target was met. No syntax, teaching material, compiler, package or website change follows from this comparison.

| Out of 32 in each column | Read exactly | Writing builds | Writing outputs | Complete writing | Repair outputs | Safe repair | Exact repair |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Blasto | 8 | 5 | 5 | 5 | 27 | 22 | 9 |
| Python | 4 | 31 | 22 | 22 | 32 | 32 | 32 |
| TypeScript | 5 | 30 | 24 | 24 | 32 | 32 | 32 |
| Rust | 2 | 27 | 23 | 22 | 32 | 32 | 32 |

Outputs require all five inputs. Complete writing adds the structural checks below. Safe repair also protects every line outside the authorized edit. Exact repair compares source after the frozen code extraction. All language comparisons use the first model answer without compiler assistance.

## Which problems did only one language solve?

Each pair of counts gives **Blasto only / peer only** on the same exercise IDs. The [results](results.json) list those IDs, both-pass and both-fail counts, 95% Wilson intervals, paired sign tests and all family scores.

| Peer | Reading | Writing | Safe repair |
| --- | ---: | ---: | ---: |
| Python | 5 / 1 | 3 / 20 | 0 / 10 |
| TypeScript | 5 / 2 | 2 / 21 | 0 / 10 |
| Rust | 6 / 0 | 1 / 18 | 0 / 10 |

Block 1 uses words or formatting and decisions. Block 2 repeats the comparison on loops and helpers. Each number is out of 16. Both blocks were fixed in advance and use different families within each skill.

| Language | Read 1 | Read 2 | Write 1 | Write 2 | Repair 1 | Repair 2 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Blasto | 6 | 2 | 2 | 3 | 12 | 10 |
| Python | 4 | 0 | 9 | 13 | 16 | 16 |
| TypeScript | 4 | 1 | 10 | 14 | 16 | 16 |
| Rust | 2 | 0 | 13 | 9 | 16 | 16 |

## Model cost per success

These counts include prompt and answer tokens spent on failures, divided by successes and rounded to the nearest token. Context was matched by content. Tokenization and program length differ across languages.

| Language | Reading | Complete writing | Safe repair |
| --- | ---: | ---: | ---: |
| Blasto | 657 | 1,520 | 226 |
| Python | 1,261 | 318 | 147 |
| TypeScript | 1,053 | 301 | 156 |
| Rust | 2,678 | 348 | 156 |

## Reading

The model had to predict every printed line. We allowed one optional final newline, with no code fence or added explanation. Each control was executed separately from the prediction. The only questions all four got right were `crosswalk` and `nursedesk`. Blasto alone got `doorbell` right, including the two rings and the space before `Knock!`. Python alone got `thereandback` right. Blasto repeated the last leg. Only TypeScript got any of the eight loop questions right, with one success on `bookstack`.

The reading differences are uncertain. Blasto's 8/32 corresponds to a descriptive 95% Wilson interval of 13–42%. The paired two-sided sign tests against Python, TypeScript and Rust give 0.219, 0.453 and 0.031. There are nine primary peer comparisons and related exercises. These unadjusted values cannot establish a general advantage.

## Writing decisions

The supplied entry header held the names, types and order fixed. A build alone earns no complete solution. Each result needs all five outputs byte for byte including the final LF, zero exit, no stderr and the required program structure. We inspected helper purity, typed signatures, calls, use of the result and whether the required loops did the work. An outer Markdown fence is presentation for code only. We made no source corrections to first answers.

- On `windowseat`, Blasto handled the missing window seat and the view preference. Python and Rust compared the seat with the word `empty` instead of the empty string. TypeScript failed to respect the view preference.
- On `freethrows` the Blasto answer repeatedly checked just the first shot in an unbounded loop. It had no exit for a successful first shot. We withheld that reply from compilation and execution and counted it as failed.
- Rust's `hillwalk` passed all inputs using an iterator with filter and sum. We required an explicit loop for the loop exercises. Accepting that iterator would add one Rust success.
- For the writing task `woodshop`, the question asked to print a Boolean result without saying which case to use. Python printed its normal `True` and `False`. The unchanged answer key uses lowercase, so this correct calculation failed the I/O check. No driver normalized the output.

Across 160 writing inputs, Blasto passed 25, Python 119, TypeScript 127 and Rust 119. Each Blasto input needed both native and WASI output. The Rust iterator and Python Boolean decisions affect one exercise apiece. Allowing the iterator or normalizing Boolean case would give that language 23 complete solutions. Neither changes the recommendation.

### Compiler help

Of the 32 Blasto writing replies, five built, 25 failed to parse, one failed compilation after parsing and one was withheld. We tried a single `check --json --suggest` pass on all 26 rejected builds. It supplied no edits. Assisted writing therefore stays at **5/32**. No other language received an automated fix, and the model never saw a diagnostic.

In 21/32 Blasto writing replies the model used Rust-style `print!` or `println!`, including the withheld reply. Some failures had more than one problem. On `crossword`, three languages copied the example's title and book count into the requested entry signature. These observations describe the replies with this prompt and this model. They do not establish that changing a language rule would improve writing.

## What counted as a safe repair?

For each writing reference we removed the closing parenthesis from the first output call. The model saw that damaged source, the same description of the fault and permission to change only that line. It had one attempt on a copy. The driver and test inputs were kept outside the reply. All 128 answers used a Markdown fence, so **zero raw replies** exactly restored the file. We removed one outer fence and allowed one optional final newline as planned.

- Blasto built and passed all five inputs on 27/32. Five of those changed a protected line by adding a semicolon. They fail the safety check. A sixth collateral change, on `clap`, also failed to build.
- Of the 22 safe Blasto repairs, nine restored the exact code. Thirteen had a valid semicolon on the damaged line. For example, adding one to the repaired output call in `download` was allowed. Adding one to the second output call in `flashcard` was outside the authorized line.
- Each peer restored the exact code on all 32 after extraction. All passed execution. This narrow copying task gives no evidence about diagnosing a wrong result, choosing a missing-value policy or repairing a live application.

The compiler alone proposed no edits on any of the 32 damaged Blasto copies. These model-assisted repairs are separate from writing and from compiler-only fixes. Nothing was applied to an original program.

## What a pair measures

The [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) fixed the [compiler and data](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a). [Commit 3119e95](https://github.com/blasto333/blasto/commit/3119e95c3ee2ae5fc85bcb1b45e70ef71a5b2f9b) froze the IDs, hashes, exact requests and scoring before inference. [Commit 5c8cedf](https://github.com/blasto333/blasto/commit/5c8cedf0a1e01634c486fba034dddfd304ef77af) published the first measurements.

We used every [fresh v2 reading program](../../open-model/fresh-reading-v2/reading.json) and [fresh v2 writing request](../../open-model/fresh-writing-v2/tasks.json). That gives 64 public exercises. Repair reuses the 32 writing exercises. Four families of eight per skill are related, and removing one delimiter is just one kind of fault. No training rows, exclusions, retries or edits to expected outputs. Five runs of one program on different inputs count as one writing or repair result.

The untuned local Qwen2.5-Coder-1.5B-Instruct Q4_K_M model received one independent request per condition using llama.cpp b8076, four CPU threads, one slot, 4,096 context, seed 42 and temperature zero. The limits were 64 answer tokens for reading and 384 each for writing and repair. We translated one existing example per skill for reading and writing. Repair had no example. No answer keys, tests, previous turns, compiler diagnostics or intact writing solutions went to the model. We reviewed the replies before compilation in offline containers. The [replay instructions](REPRODUCE.md) cover isolation, versions and checks.

All 960 intact reference executions matched their expected output byte for byte. Each language ran 32 reading cases and 160 writing inputs. Unchanged Blasto 0.4.0 from source ran on native Linux and WASI through Node. The other paths were CPython 3.12.14, TypeScript 5.9.3 with strict checking and no emit on error followed by Node 24.22.3, and native Rust 1.88.0 with overflow checks. All 128 damaged controls failed to build. No compiler-only suggestion repaired any damaged control.

## How much code belongs to the driver?

These totals use the same model tokenizer without special tokens. Each cell covers 32 correct reference programs. The typed function count includes the header, helper definitions and output calls. The driver adds argument parsing and the entry call. No driver code was required from the model.

| Language | Reading functions | Extra CLI | Whole | Writing functions | Extra CLI | Whole |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Blasto | 1,580 | 0 | 1,580 | 1,311 | 0 | 1,311 |
| Python | 1,509 | 399 | 1,908 | 1,190 | 481 | 1,671 |
| TypeScript | 1,670 | 686 | 2,356 | 1,320 | 768 | 2,088 |
| Rust | 1,642 | 1,131 | 2,773 | 1,337 | 1,253 | 2,590 |

Blasto's compiler supplies its CLI entry point. Python used the fewest tokens for the typed functions in both suites. These measurements describe the chosen [reading](reading.json) and [writing](writing.json) translations with fixed drivers. They do not measure the ability to generate argument parsers or binary size.

Equivalent inputs here mean the saved strings, booleans and integers in order. Python does not enforce type annotations at runtime, TypeScript numbers can represent all saved integers exactly and Rust uses borrowed string arguments. The Rust entry is named `solve` because the CLI driver owns `main`. Case conversion, whitespace handling and numeric ranges can differ outside these inputs. For example, the generated Rust `groceries` answer trimmed the result. It passed all five stored cases but could discard spaces on another shopping list.

## Audit and limits

The [raw records](records.jsonl), [builds and outputs](evidence.jsonl) and [reference token counts](tokens.json) can be audited without a model. Five reading replies hit the token limit and counted as failures. We recorded 1,240 program runs from reviewed model replies and no Blasto native/WASI disagreement. An independent reviewer checked the freeze, leakage controls, readings, writing scores and first repair block. The scoring and isolation tests passed, including rejection of incorrectly typed TypeScript.

This study changes only session 16. Reviewing the language reference, examples, plans, packaging and website showed no change needed there. No model runs in CI. A claim about a language change would require a separate experiment, new evidence on unseen families and independent safety checks.
