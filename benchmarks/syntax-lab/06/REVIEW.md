# Should a local total use `+=`?

**Keep `total = total + n;` for now.** Two more writing replies used the exact update with the shorter form. It solved no extra programs, gained no correct output predictions and lost one safe repair on balance. The small public sample cannot show that either spelling is generally easier.

| Paired result | Current | `+=` | Both | Only `+=` | Only current | Neither |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Exact reading | 7/24 | 7/24 | 7 | 0 | 0 | 17 |
| Complete writing, first reply | 8/11 | 8/11 | 8 | 0 | 0 | 3 |
| Complete writing, up to one compiler pass | 8/11 | 8/11 | 8 | 0 | 0 | 3 |
| Safe one-statement repair | 2/29 | 1/29 | 0 | 1 | 2 | 26 |

The [paired results](results.json) include IDs, tokens and intervals. The predeclared rule requires better first writing in both family groups to advance. In the range and while group both solved 3/3 writing tasks and 2/6 reading tasks. In the other families both solved 5/8 and 5/18 respectively. The repair gain came from a list loop. Both losses came from range loops. On the three main outcomes the current form tied twice and led once, meeting the keep rule. There was no further disjoint set or second installed model. No case was resampled.

The 95% Wilson intervals are wide. Both arms span 15–49% on reading and 43–90% on writing. Repair spans 2–22% for current and 1–17% for plus. Exact two-sided paired sign tests give p = 1 for each main comparison. These are descriptive because families repeat. Neither reading nor writing has the 32 distinct exercises needed to assess the 26/32 project target. A change would still need previously unseen exercises, target parity, a compatibility plan and a separate review.

## Reading

The same seven predictions were correct in both arms, including one of two inactive controls. Excluding the controls leaves 6/22 each. In `market`, the current reply got the item count right and the plus reply missed it. Both predicted spending 14 instead of 8, so both failed. Predictions never substitute for execution.

## Writing

Both arms solved the same eight tasks. The shorter spelling gained exact updates on `bins` and `freethrows`, where the current arm had written `+=` too. That difference disappeared after one compiler pass. We count an exact update when the running value gets the intended addend in the assigned spelling, even if another part fails.

| Out of 11 answers per arm | Current | Plus | Current after compiler | Plus after compiler |
| --- | ---: | ---: | ---: | ---: |
| Exact update | 9 | 11 | 11 | 11 |
| Built for both targets | 8 | 9 | 10 | 9 |
| Saved inputs passed out of 51 | 36 | 39 | 40 | 39 |
| Complete programs | 8 | 8 | 8 | 8 |
| Explicit type diagnostics | 0 | 0 | 0 | 0 |
| Wrong input signature | 0 | 1 | 0 | 1 |
| Accidental overwrites | 0 | 0 | 0 | 0 |

We inspected [all writing replies](write.jsonl) and [both compiler suggestions](write-checks.jsonl). A complete program had to build, take the ordered argument types, pass all saved inputs and any inline tests on Linux and WASI, use the requested loop or list and make the intended update. No selected task required a helper. Renaming parameters was allowed. Manual inspection caught a signature mismatch in a reply that failed to parse. We counted explicit compiler type diagnostics separately from parse errors, and counted an overwrite only when it discarded the running value.

- In `freethrows`, the plus arm counted consecutive hits but printed a second variable that only changed after three hits. It passed three of five inputs. The compiler fixed the current spelling, but that program kept counting after a miss. Its assignment of 3 was to a separate output variable, leaving the running count untouched.
- In `bins`, the plus arm passed one array to `main` instead of four integers. Parsing stopped at that signature. The corrected current program iterated zero times over each empty bin. It passed only one of five inputs.
- In `tally`, both replies tried to split text with method syntax and single quotes. Both failed to parse. Neither received a compiler edit.

## Safe repair

Only three [replies](repair.jsonl) supplied a valid single replacement after removing one outer fence. All three exactly restored the statement and passed every saved input on both targets. Neither arm returned any byte-exact statement without a fence. We rejected other replies before compilation and kept them in the denominator. [The checks](repair-checks.jsonl) show each decision.

| Out of 29 replies per arm | Current | Plus |
| --- | ---: | ---: |
| Intended exact update visible anywhere | 21 | 27 |
| Overwrite left in place | 2 | 1 |
| Extra lines after removing a fence | 25 | 28 |
| One line missing the semicolon | 2 | 0 |
| Exact whole program returned instead of a statement | 4 | 19 |
| Explicit type diagnostics on admitted edits | 0 | 0 |
| Exact statement restored and safe | 2 | 1 |

Plus gained `cards-reading/market` and lost `cards-reading/savings` and `fresh-reading/relay`. The current arm retained the overwrite in `coffee` and `stamps`, the plus arm in `lake`. The reset after a loss in `winstreak` is intentional. No protected bytes or tests were changed.

**The response format matters.** As a descriptive check, 19 plus replies reproduced the entire correct source after removing an outer fence and trimming outer whitespace, compared with four current replies. This favors plus on a different task. The frozen repair task allowed only one statement. We never applied a line extracted from a larger response. Some longer answers would change unrelated behavior, such as dropping the unit from `plants`. A future independent study could test a whole-file response contract with a protected diff.

## Token cost

| Skill | Current prompt + answer | Plus prompt + answer | Current tokens per success | Plus tokens per success |
| --- | ---: | ---: | ---: | ---: |
| Reading | 6,801 + 85 | 6,703 + 84 | 984 | 970 |
| Writing | 7,801 + 843 | 7,757 + 720 | 1,081 | 1,060 |
| Repair | 20,456 + 1,153 | 20,338 + 1,490 | 10,805 | 21,828 |

These totals include failed answers. The compiler needed no additional model tokens. All 128 replies finished within budget.

## What changed between the two requests

[The frozen plan](protocol.json) is in [455bb3a](https://github.com/blasto333/blasto/commit/455bb3aa631671ba27351bbba01c7905c21a5622), before any inference. The [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) pins the compiler and data to [900e0cb](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a). This is a local spelling experiment. The compiler, public examples and guides are unchanged.

- **Reading** used the [existing context](../../open-model/contexts/reading.txt), each program and its named inputs. Only the update in the example and the source changed. We accepted the exact output with at most one final newline.
- **Writing** used [short-v3](../../open-model/contexts/short-v3.txt) without its test, the saved request and a requirement to accumulate into a mutable local in the assigned form. We changed the example update and matching instruction. The model saw no reference implementation or test inputs.
- **Repair** used that same writing context and a damaged copy. We changed the first update into an overwrite in both arms. We named the line and explained the intended operation. This measures replacing a known bad statement. It says little about finding a bug unaided. Only one statement could change. We kept the rest of the file and all checks outside the edit. Every damaged copy built and failed at least one saved input on each target. Two damaged loops can stall, so execution is bounded.

We selected by syntax across the public evaluation suites before scoring. We found 24 eligible programs among 264 reading rows. Two skip the update on their saved branch (`museum` and `garden`). Among 320 writing rows with source, seven qualified. Two chained additions would change grouping and potentially the point of overflow. We excluded them and 311 other rows without the update. Four of 40 tasks without reference source explicitly requested a suitable count, sum or fixed increment. For example, we excluded `holdout/savings` because it combines doubling with addition. This gave 51 saved writing inputs. Repairs reused the 22 active reading sources and seven writing sources with 57 inputs. We counted each program once per skill, including `market` with two updates. Skills overlap and families repeat, so their scores cannot be added together.

[The spelling gate](dialect.py) accepts only plain, unshadowed mutable locals with a single name or literal as the operand. It rejects mixed spellings, complex targets, compound multiplication and ambiguous expressions. In all 31 source fixtures, each arm rejected its counterpart and both lowered to byte-identical code. We checked that code once on both targets. This preserves the same read, addition and assignment in that order. In the existing unsigned byte example, 248 plus 7 reached 255 and 249 plus 7 printed the old value before failing on overflow. Both arms rejected adding a boolean. These controls are separate from model scores.

## Reproduce the audit

From the repository root, the offline summary needs only Python. It reads [the predictions](read.jsonl), the writing and repair replies, [the manual review](review.json) and the per-target checks. It verifies request identities and recomputes the paired counts. It does not compile replies or contact a model.

```sh
lab=benchmarks/syntax-lab/06
python3 -IB "$lab/study.py"
python3 -IB "$lab/summary.py" | diff -u "$lab/results.json" -
```

To repeat execution, first read every reply, compiler proposal and scoring script. Use disposable Linux with Bubblewrap, user namespaces, prlimit, GCC, the standalone Rust 1.88.0 toolchain with wasm32-wasip1, Node 24.22.3 and Python 3.12.14. Build the unchanged compiler with `cargo build --release --locked`. The sandbox creates new namespaces with no external network, credentials or checkout, drops capabilities and limits temporary storage, memory, processes, output and runtime. A program gets two CPU seconds and five wall seconds per input. A compiler command gets 20 and 30 respectively. Isolation failure stops execution.

```sh
out=$(mktemp -d)
python3 -IB -m unittest discover -s "$lab"
python3 -IB "$lab/score.py" --reviewed write --out "$out/first.jsonl"
```

Inspect any suggestions in the first file before running the following commands. The saved review binds approved copies to their hashes. The check files keep both builds and each saved input in protocol order.

```sh
python3 -IB "$lab/score.py" --corrections "$out/first.jsonl" --out "$out/write.jsonl"
python3 -IB "$lab/score.py" --reviewed repair --out "$out/repair.jsonl"
diff -u "$lab/write-checks.jsonl" "$out/write.jsonl"
diff -u "$lab/repair-checks.jsonl" "$out/repair.jsonl"
```

For a separate local replication only, use the [pinned setup](../../open-model/README.md#how-to-repeat-the-run) and verify both download hashes against the plan. We ran untuned Qwen2.5-Coder-1.5B-Instruct Q4_K_M with llama.cpp b8076 on four CPU threads, context 4096, one slot, seed 42, temperature zero and 384 answer tokens. With that server on loopback port 18437, `python3 -IB "$lab/collect.py" --local-run "$out/replies.jsonl"` sends one fresh request per condition in the frozen order. Split by the `skill` field without reordering. Review new replies independently before scoring. Hardware and runtime can affect replies. Never run inference in public CI.
