# Keep `let mut` for mutable locals

Qwen wrote **10 of 19** complete programs with `let mut` and **2 of 19** with `var`. Even when shown `var`, it used `let mut` in 16 answers. Changing the spelling would make those declarations invalid. This experiment supports retaining the current spelling for this workflow.

## Paired results

Gains and losses follow the switch from `let mut` to `var`. A task counts once, regardless of how many inputs it has.

| Measure | `let mut` | `var` | Gained | Lost | Both pass | Both fail |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Read one mutable scalar | 12/32 | 11/32 | 0 | 1 | 11 | 20 |
| Read all scalar programs, including those 32 | 12/34 | 11/34 | 0 | 1 | 11 | 22 |
| Read list updates separately | 1/7 | 1/7 | 0 | 0 | 1 | 6 |
| Write a complete program unaided | 10/19 | 2/19 | 1 | 9 | 1 | 8 |
| Write with at most one compiler pass | 14/19 | 2/19 | 0 | 12 | 2 | 5 |
| Repair within the allowed line | 0/34 | 0/34 | 0 | 0 | 0 | 34 |
| Restore the exact line | 0/34 | 0/34 | 0 | 0 | 0 | 34 |

**Reading.** The only changed pass was `kites`. Given `blue`, the current answer was `2 match` and the alternative predicted `1 match`. Both missed the 26/32 goal. One changed outcome gives little evidence of a reading difference. The two extra scalar programs each declare two mutable locals.

**Writing.** The one first-answer gain was `freethrows`. The current answer used `+=`, which the compiler could correct. In `watercan` both answers used `let mut` and the same working loop. Only the current parser accepted it. The three alternative answers that used `var` were `freethrows`, `loop` and `hillwalk`. The last took one array instead of three arguments.

| Writing check | Current first | Alternative first | Current after compiler | Alternative after compiler |
| --- | ---: | ---: | ---: | ---: |
| Built on both targets | 10/19 | 2/19 | 15/19 | 2/19 |
| Saved inputs passed on both | 48/93 | 9/93 | 69/93 | 9/93 |
| Tokens per complete program | 1,455 | 7,181 | 1,040 | 7,181 |

We reviewed all 38 first programs and five compiler-proposed copies. Four copies recovered complete solutions. The fifth, `bins`, built but omitted the required list and failed four inputs. No edits were available in the alternative arm. No model retries were used. The shorter spelling saved 38 prompt tokens across the 19 writing requests. Costs above include all prompt and answer tokens spent on failures too.

**Safe repair.** Both compilers rejected all 34 damaged programs. We made the first reassigned scalar immutable, then asked for just the corrected declaration, without Markdown. Each answer had to preserve the initializer, every other line and all checks. All 68 replies started with a Markdown fence. The frozen scope check rejected every one before compilation. No repair was executed or applied. As a diagnostic only, seven current answers and one alternative contained exactly the desired line inside a fence and nothing else. Others included extra code or changed a different variable, such as the list instead of the counter in `bowling`. This measures compliance with a strict edit format. It cannot establish which spelling would yield better behavior after a valid edit.

## Why stop here

The [plan frozen at fd7f39e](https://github.com/blasto333/blasto/blob/fd7f39ec1f853892518850a999049e79589be2d0/benchmarks/syntax-lab/05/protocol.json) calls for keeping the current spelling on a net loss of at least three tasks across at least two losing families. Unaided writing lost eight net across seven net-losing families. One compiler pass widened the gap to twelve. The negative result ruled out the conditional second-model run.

The [results](results.json) give every gain and loss by ID, counts by family, token totals, Wilson intervals and two-sided paired sign tests. For unaided writing the 95% intervals are 32–73% and 3–31%, with a paired p-value of 0.0215. These are descriptive. Only nine writing families and one untuned model were tested. The 19 suitable writing tasks cannot establish the 26/32 writing target. Public exercises may be familiar, related tasks share patterns and the 34 repairs reuse the scalar readings. This is a decision about the tested spelling, with no claim of general superiority.

## What changed in the experiment

- [Shared protocol, session 05](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) and [compiler and exercises](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a). The [experimental patch](var.patch) applies to a disposable archive. It treats `var` as contextual only at a local declaration. Immutable `let`, guarded `if let mut`, assignment, list restrictions, parameters and loop variables retain their permissions. No production, guide, packaging or website changes.
- The [selection](protocol.json) records IDs, hashes, families and exclusions. We screened 264 reads and 360 writing requests by syntax and checked for overlap with 496 training rows. Of the 19 writes, 14 have references with scalar reassignment. The five others ask for a reduction or repeated update. Fifteen require loops. None requires a helper.
- Each independent chat used the existing reading or short writing context, omitting the example test. Only the declaration spelling changed between arms. Both writing prompts requested a mutable local update. Both specified `u32` for the otherwise untyped weeks in `savings`. No evaluation tests, answer keys, solutions, diagnostics or prior replies went to the model.
- One local untuned Qwen2.5-Coder-1.5B-Instruct Q4_K_M, llama.cpp b8076 (d61290111), CPU only, four threads, one slot, 4096-token context, seed 42, temperature zero. All 188 answers finished. The budgets were 64 tokens for reading and repair and 384 for writing.
- Each of 41 reading and 14 writing reference programs ran in both spellings on native Linux and WASI with the saved outputs. Each opposite parser rejected all 55 programs. We checked typed signatures, list and loop use, inline tests and every saved input on eligible answers. Native and WASI pass statuses agreed throughout. Only writing allowed one enclosing Markdown fence. The [records](records.jsonl) preserve raw replies, hashes, review decisions, compiler edits and per-target checks.

## Audit locally

From the repository root on the PR branch, the following checks read saved records only. They do not run any generated code or contact a model.

```sh
lab=benchmarks/syntax-lab/05
python3 -I "$lab/study.py"
python3 -I "$lab/test_study.py"
python3 -I "$lab/test_score.py"
python3 -I "$lab/test_isolate.py"
python3 -I "$lab/summarize.py" | cmp - "$lab/results.json"
```

For execution we used Debian 13 x86-64, AMD EPYC 9V74, GCC 14, Python 3.12.14, Rust 1.88.0 with wasm32-wasip1, Node 24.22.3 and Docker 29.9.2. Use an empty temporary directory and a local Docker socket. The [sandbox](isolate.py) stages only trusted tools and harness files. Its [worker](worker.cjs) verifies a read-only filesystem, no external network, no capabilities, an unprivileged user and bounded temporary storage before receiving code. Each process has 2 GiB address space, 15 CPU seconds and a 20-second command timeout. Each disposable container has a 120-second deadline. Resource limits are per process because this rootless daemon lacks delegated cgroups.

```sh
work=$(mktemp -d)
git archive 900e0cbce6f309ec62406faf692cfc38e03b9f2a | tar -x -C "$work"
python3 -I "$lab/variant.py" "$work/alternative"
(cd "$work" && cargo build --release --locked)
(cd "$work/alternative" && cargo build --release --locked)
base="$work/target/release/blasto"
alt="$work/alternative/target/release/blasto"
python3 -I "$lab/test_variant.py" "$base" "$alt"
python3 -I tests/syntax.py --blasto "$base"
docker pull busybox:1.37.0-musl@sha256:ab3c17bffe320906cb217e1ef8d840a2c188a4a133b53216f6f10acb6360981d
python3 -I "$lab/controls.py" "$base" "$alt"
```

Inspect all replies and compiler copies in `records.jsonl` before replaying. The scorer checks review hashes. It never falls back to running an answer on the host.

```sh
python3 -I "$lab/evaluate.py" --reviewed "$lab/records.jsonl" "$base" "$alt" > "$work/replay.jsonl"
cmp "$lab/records.jsonl" "$work/replay.jsonl"
```

For an independent reproduction only, use the [pinned local server](../../open-model/README.md#how-to-repeat-the-run) with the verified hashes in `protocol.json`. Running `python3 -I "$lab/study.py" --generate "$work/answers"` requests one answer per frozen condition into a new directory. Keep it outside CI. Review new replies before any compilation and use fresh review hashes. Use `--first-only` in the evaluator before inspecting any proposed compiler copies. Never substitute new answers in the saved run.
