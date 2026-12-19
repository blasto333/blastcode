# Keep required semicolons for now

Newlines gained two complete programs and one safe repair. They did not improve reading or builds. The two writing gains came from output choices. Neither version lost a writing task to a missing required delimiter. This small comparison gives us little reason to change the compiler.

| First answer, 32 pairs per skill | Semicolons | Newlines | Newline gains | Losses |
| --- | ---: | ---: | ---: | ---: |
| Exact reading | 8 | 8 | 0 | 0 |
| Writing, both builds | 15 | 15 | 0 | 0 |
| Writing, all outputs | 13 | 15 | 2 | 0 |
| Writing, complete without help | 10 | 12 | 2 | 0 |
| Safe model repair | 0 | 1 | 1 | 0 |
| Exact one-line restoration | 0 | 1 | 1 | 0 |

**Reading.** The same eight predictions passed. Only `tide` and `crossword` produced different raw replies. Both predictions were wrong on each. On `banner`, both answers added a space before the number.

**Writing.** Each arm had nine replies outside the subset, eight more rejected by the compiler and 15 builds. Of the 23 admitted pairs, 21 lowered to identical programs. The stock reply to `duration` put hours and minutes on one output line for all five inputs. On `boarding` it omitted the word `Pier`. Both newline programs printed the right lines. Across 165 inputs, 65 passed with semicolons and 75 with newlines. Both arms changed required parameter names in `locker`, `hillwalk` and `warmdays`, so those output successes failed the complete-program check. No compiler corrections were used.

**Repair.** The model returned more than the permitted line on 30 of 32 tasks in each arm. Eleven per arm even reproduced the whole original program after fence removal and allowing a final LF. They still exceeded the edit region. The stock replies to `shelf` and `folds` each lacked a required semicolon. The newline reply to `badge` used an unsupported slice. Only the newline repair to `postage` restored the exact line and passed all six of its inputs, including the express charge. That is 0 versus 6 successful inputs out of 165, retaining failed proposals. The result mostly measures whether Qwen followed the one-line instruction.

**Source boundaries.** We detected no accidental same-line statement joins in any of the 128 code replies. Writing had zero missing delimiters in either arm. Among one-line repair replies we found two missing stock terminators and zero missing newlines. Counting even rejected multi-line repairs in the hole gives five versus zero, explained below. The newline arm used three unexpected semicolons in writing (`tally`) and five in rejected repairs (`fields`, `substitute`). The stock repair to `surnames` put a semicolon after an unsupported bare call.

| Prompt plus answer tokens per success | Semicolons | Newlines |
| --- | ---: | ---: |
| Reading | 1,159 | 1,159 |
| Complete writing | 1,283.90 | 1,078.92 |
| Safe repair | No successes | 14,070 |

**Decision.** All 192 calls finished once. All 362 reference inputs passed and there were no target disagreements. Newlines missed the predeclared 26/32 reading and writing targets and the minimum net gain of three in one skill. No second-model run was triggered. The exact two-sided paired tests give p = 1 for reading, 0.5 for writing and 1 for repair. The [results](results.json) include 95% Wilson intervals. For example, complete writing spans roughly 18–49% with semicolons and 23–55% with newlines. These are descriptive estimates from reused tasks with related families and one model. They do not establish equivalence or superiority. A future change would still need independent, unseen families, compatibility planning, safety checks and separate review.

## What changed in the comparison

The [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) fixes the compiler and exercise [snapshot](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a). That was also the branch point from main. The [plan](protocol.json) was pushed in [cbd32b8](https://github.com/blasto333/blasto/commit/cbd32b88a3739425ce0802e6fa331c69813da654) before inference. It contains the exact prompts, source and request hashes, expected behavior, selection, exclusions and decision rule.

- [Selection](select_cases.py) used 352 public evaluation exercises from four reading suites and eight writing suites. We excluded 189 without a required ending, 64 outside the eight-per-suite reading sample, two close training relatives and one duplicate short ID. No selected task text or source matched any of 496 training rows after whitespace removal. Three unrelated training rows share short IDs (`badge`, `postcard`, `stamps`). The 96 IDs are distinct, but these are related tasks. [Results](results.json) group them by the first applicable feature in the order helper, loop, choice, binding, consecutive prints.
- The [line parser](endings.py) checks each complete statement, block and helper result before translating. Each arm rejected the other on all 96 references. Stock Blasto rejected all 150 individual removals of required semicolons (67 bindings, 56 prints, 22 assignments, four breaks, one continue). A print immediately before a closing brace can already omit its semicolon. We showed it bare in both arms. The stock validator accepts either ending there. The newline validator forbids statement semicolons throughout.
- Both renderings lower to identical input for the same stock compiler. Of 96 originals, 92 were already identical to that input. Only five optional print semicolons changed in `tide`, `signups`, `chant` and `readinglog`. The 12 stored inputs for those four passed before and after normalization on both targets. All 11 helper results stayed bare. Comments and semicolons inside strings were absent from the exercises. Separate tests cover them, including escapes, Unicode and CRLF. We reject multiline expressions, block strings, ambiguous continuations, extra statements on one line and unsupported syntax.
- Reading used the existing named-input context and code. Writing used only the original specification with a fixed instruction and two examples from `short-v3.txt`, omitting tests and example outputs. Repair used a disjoint set of writing tasks. Both copies lost the same first required statement, including its ending (16 bindings and 16 prints). The model saw the task and damaged copy. The only permitted edit was a single replacement line. No answer key, hidden cases, intact reference solution or other model answer went to the model.

## How we checked the answers

Reading accepts the exact text with one optional final LF. For code we removed at most one enclosing Markdown fence. A repair can also have one terminal LF. Exact repair compares the reconstructed source byte for byte, including indentation. Behavior additionally requires valid syntax, unchanged protected code and passing every saved input on both targets. External tests stay outside the worker. No edit was applied to a live program.

[Manual review](reviews.json) covered safety, helper calls, required loop behavior and protected choices. Only reviewed, in-subset answers went to the compiler. The isolated worker checked each program, read signatures with `doc --json`, and built it separately for native Linux and WASI. Each saved input had to exit successfully with exact output plus LF on both. We checked argument types, order and any prescribed names. Writing used no compiler edits or model retries. The repair scores are for the separate model-assisted task.

## What counts as a missing delimiter or join

The source diagnostics count missing required semicolons for stock and missing physical breaks for newline. A recognizable statement followed on the same line by another statement, a control header or a result counts as a join even with a separator. Thus joins can overlap missing delimiters. We count visible unexpected semicolons separately. These counts cannot infer author intent from arbitrary malformed text.

After the freeze we hardened recognition of malformed separators, numeric tokens and unsupported call chains, and stopped reserving internal parser labels as source names. I replayed all 128 code replies with both parser versions. Eligibility and translated code agreed for every reply. The frozen diagnostic misread six terminated statements as missing a semicolon by stopping partway through unsupported expressions in `tickets`, `length`, `tally`, `handle` and `chores`. It also missed four visible semicolons in newline replies (`tally`, `fields`, `substitute`). The corrected counts use the actual tokens. No frozen request, reference conversion or pass rule changed.

The safety check rejects multi-line replacements before compilation. We still measure recognizable boundaries as if each entire proposal occupied the hole. The two one-line stock replies each missed a semicolon. Including out-of-scope replies raises this count to five. Two of the extra three are at a boundary with retained text where `postage` and `proof` repeated an existing print. The third is between the proposed prints in `proof`. A malformed fragment can hide a boundary, as with the unsupported slice in the stock `badge` reply. The counts only describe recognized statements.

As a supplementary output check, `collapsed_output_inputs` lists one-based cases where both targets printed exactly the expected lines concatenated with all internal LFs removed. This check does not affect the decision.

## Reproduce and audit

The [reading](reading.jsonl), [writing](writing.jsonl), [repair](repair.jsonl) and [reference](references.jsonl) records are data. Treat every reply as untrusted. Run these offline checks in this directory with Python 3.12. They make no model calls and execute no replies.

```sh
python3 -IB experiment.py verify
python3 -IB test_endings.py
python3 -IB test_score.py
python3 -IB test_isolate.py
python3 -IB score.py
```

For a fresh study, build the pinned snapshot in a separate clean directory with Rust 1.88.0, `wasm32-wasip1` and `cargo build --release --locked`. Set `BLASTO` to the absolute path of that release CLI. Use the [pinned local setup](../../open-model/README.md#how-to-repeat-the-run) and verify both SHA-256 values in the plan. We used the untuned Qwen2.5-Coder-1.5B-Instruct Q4_K_M with llama.cpp b8076 (d61290111), CPU only, four threads, one slot, 4,096 context, seed 42 and temperature zero. Each independent request gets 64 answer tokens for reading or 384 for code. Token costs include all prompt and completion tokens divided by successful tasks. Hardware or runtime changes can affect generation.

Use a fresh private working directory outside the repository for `WORK`. Start the local server as linked above on loopback port 18437. The following commands are for an explicit local run only. Never run inference or compile replies in public CI.

```sh
python3 -IB check_stock.py --blasto "$BLASTO"
python3 -IB experiment.py infer --out "$WORK/answers"
image=$(python3 -IB isolate.py --blasto "$BLASTO" --sysroot "$(rustc --print sysroot)" --node "$(command -v node)")
SYNTAX07_IMAGE="$image" python3 -IB test_isolate.py
python3 -IB measure.py references --image "$image" --out "$WORK/runs"
python3 -IB measure.py writing --arm newline --answers "$WORK/answers"
```

Repeat the last inspection command for each code skill and arm. Read every proposal and the task before allowing execution. Record each batch digest, safety exclusions and structural failures in a fresh `$WORK/reviews.json` following the saved schema. To measure a reviewed batch, repeat its inspection command with `--reviewed DIGEST --image "$image" --out "$WORK/runs"` and supply `--unsafe` followed by any excluded IDs. Never reuse review decisions for different replies. Run `python3 -IB score.py --collect "$WORK/answers" --runs "$WORK/runs" --directory "$WORK"` to collect and score that run. Omit `--collect` and `--runs` to verify it.

The repeat gate stayed closed here. For a triggered repeat use a separate working directory, the [pinned second model](../../open-model/SMOL.md) and the same `--model smollm2-1.7b-instruct` option for inference, measurement, collection and replay. The scorer checks both the selected identity and the model-specific request hash. A GitHub review caught a missing model argument in the latter stages. Offline tests now exercise the repeat path with empty reservations and reject mixed identities and mismatched hashes. No second-model replies were generated.

The [runner](isolate.py) targets Debian 13 x86-64 with GCC 14 and Node 24.22.3. It builds an offline image from selected local binaries and libraries and the hash-checked WASI harness. Each program has a fresh non-root, read-only container with no network, credentials or host mounts. Only the source and arguments go in. The rootless daemon here lacks cgroups. Per-process resource limits, a 128 MiB temporary filesystem, output caps, timeouts and automatic removal bound the work. Node's WASI implementation alone provides no isolation.

## Verification and scope

All 19 local test methods passed with the image enabled. The clean snapshot also passed the 12 core syntax checks, 25 syntax edit tests and 52 documented program checks. The initial independent review reproduced the reading results and flagged interrupted-request accounting and partial replay. A reservation without an answer now counts as an unsuccessful attempt with unknown token cost. Reading-only replay verifies just its subset and refuses to overwrite complete results.

The repository overview, goals, plan, language and packaging guides, examples and website need no changes for this research. Nothing was merged, deployed or released.
