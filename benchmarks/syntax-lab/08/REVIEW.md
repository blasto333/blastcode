# Session 08 · Should an if condition need parentheses?

**Defer.** Requiring parentheses improved safe repair by two tasks, reduced complete writing by one and left reading tied. Keep current behavior. Neither spelling met the project target of 26/32 on both reading and writing. The [frozen decision rule](protocol.json) called for a repeat only on a net gain in complete first writes with no regressions in the other skill totals. We left the disjoint text predicates unused.

## Results from the local Qwen model

Each row covers 32 paired exercises. Gains and losses count programs that passed only with or only without parentheses, respectively.

| Outcome | Bare | Parenthesized | Both | Neither | Gains | Losses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Exact reading | 16 | 16 | 15 | 15 | 1 | 1 |
| First builds | 24 | 24 | 23 | 7 | 1 | 1 |
| Complete first writes | 14 | 13 | 12 | 17 | 1 | 2 |
| Builds after compiler help | 25 | 24 | 23 | 6 | 1 | 2 |
| Complete after compiler help | 14 | 13 | 12 | 17 | 1 | 2 |
| Safe repairs | 1 | 3 | 1 | 29 | 2 | 0 |
| Exact restorations | 1 | 3 | 1 | 29 | 2 | 0 |

**[Reading](primary/read.jsonl)** gained `pancakes` with both output labels intact and lost `matinee` with $21 instead of $12. In the nested `sundae` program, both capitalized `mint`. Only the bare answer chose Fudge, the right topping. Both predictions failed exact comparison.

**[Writing](primary/write.jsonl)** gained `fare` because the bare answer tried an unsupported cast. It lost `windowseat` and `lostscarf` to wrong conditions. Four replies in the parentheses arm used bare conditions in loops. Both spellings solved the nested washer task (`header-writing/laundry`) on all five inputs. Both omitted the required helpers in `donations` and `nickname` despite passing all outputs. The only successful helper task was the parenthesized `fare`, which calls the helper with the two inputs and prints its result. Neither arm solved a loop task.

**Compiler help** changed only the bare `warmdays` increment. The loop then counted correctly but the program still called the input `min` instead of `minimum`. Bare programs passed 95/160 inputs before and 100/160 after. Parenthesized programs passed 91/160 both times.

**[Repair](primary/repair.jsonl)** succeeded on `bikehire` in both arms and on `trios` and `chapter` only with parentheses. Every safe fix exactly restored the missing header. Neither nested washer repair stayed within the allowed edit. The parenthesized answer supplied the correct inner test but also rewrote both branches. Overall 31 bare and 28 parenthesized replies exceeded the single-header format. One more parenthesized reply, `hatrow`, ran out of tokens. These failures limit what this run says about choosing the right condition.

**Target checks.** All 64 reference pairs matched on 192 saved inputs per arm and target, including every nested case. Both generated `cashdesk` programs subtracted unsigned values in a fixed order. The bare one failed on shortages, the parenthesized one on overpayments. Those failures exited with 101 on Linux and 1 on WASI. The targets agreed on stdout and which inputs passed. Both programs failed.

| Skill | Bare tokens per success | Parenthesized tokens per success | Bare 95% interval | Parenthesized 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Reading | 584.38 | 589.94 | 34–66% | 34–66% |
| Writing, before or after compiler help | 1,109.14 | 1,211.85 | 28–61% | 26–58% |
| Safe repair | 5,375.00 | 1,845.67 | 0.6–15.7% | 3.2–24.2% |

The two-sided exact paired p-values are 1 for reading, 1 for complete writing and 0.5 for safe repair. Two additional repairs on one model do not establish a reliable advantage.

## What changed in each pair

The [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md) pins the compiler and exercises to [900e0cb](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a). We froze the [plan](protocol.json) and [prompts](study.py) in [6568863](https://github.com/blasto333/blasto/commit/6568863daa28fb6fe5c5b037fcd023af5fdb1dc4) before inference.

* **Selection.** We took every ordinary boolean condition in six existing suites, before consulting any scores. We excluded 48 of 80 reading programs and 48 of 80 writing tasks without a boolean `if`, including the checked conversion in `snooze`. The 64 distinct programs have 38 reading and 36 writing condition sites. None matched the source or nonempty request of a training row among the 496 checked. A path plus ID identifies each task. The two writing tasks called `laundry` are different.
* **Isolation of the rule.** The compiler already accepts grouping. Each experimental check requires its own spelling at every site and rejects mixed headers. Only the outer pair changes, including in nested branches and `else if`. Grouping inside expressions like the one in `bikehire` stays intact. Both sources go directly to the same compiler. Tests check round trips, opposite spelling rejection and exact preservation of operators, values, branch bodies and braces.
* **Requests.** The untuned model answered once per spelling with seed 42 and temperature 0. The spelling shown first alternated by pair. Reading used the existing named-input prompt and reading context. Writing used the task and existing focus-write context with matching condition example and instruction. Repair used the task and damaged source with the same short example of a header. Each request was a fresh chat. Only reading included saved arguments. No request included answer keys, tests, an intact writing solution or prior replies. Generated programs can differ in logic. We score those differences as outcomes.
* **Scoring.** Reading permits one optional final newline. Writing accepts one outer presentation fence. Complete programs must use the assigned spelling, have the requested argument names, order and types, use the required helper or loop, satisfy inline tests and match all five saved inputs on both targets. Purity is required when the exercise asks for it. Only rejected builds that pass the spelling check are eligible for one compiler suggestion pass. This never sends another model request.
* **Safe repair.** We replaced the last header, including `if` and any outer parentheses, with the same marker in both copies. We allowed only a single replacement header, with surrounding whitespace ignored. Braces, comments and extra statements were rejected. Prefix, suffix and external cases stayed fixed. A repair must pass the same checks as a complete program. Exact header restoration is separate. Passing five cases does not prove equivalence on every input.
* **Uncertainty.** The [results](results.json) report descriptive Wilson 95% intervals and two-sided exact tests on discordant pairs. Token cost divides all prompt and answer tokens, including failures, by successes. These public examples share patterns, and repair reuses the writing exercises. Each skill has 32 pairs. Pooling the skills would overstate the sample.

## Reproduce and audit

Use the PR branch, which started at the pinned snapshot. Main moved during the run and changed the shared prompt generator. The freeze check deliberately rejects a changed generator hash. From a later checkout containing this session, reconstruct the measured tree in a fresh directory first.

```sh
snapshot=$(mktemp -d)
git archive 900e0cbce6f309ec62406faf692cfc38e03b9f2a | tar -x -C "$snapshot"
git archive HEAD benchmarks/syntax-lab/08 | tar -x -C "$snapshot"
cd "$snapshot"
```

The run used Linux x86-64, Rust 1.94.0 with `wasm32-wasip1`, Node 24.22.3, Python 3.12.14 and rootless Docker 29.9.2. From the repository root, these checks verify the frozen payloads and records and reproduce the counts without inference or executing generated code.

```sh
lab=benchmarks/syntax-lab/08
python3 -I "$lab/study.py"
python3 -I -m unittest discover -s "$lab"
python3 -I "$lab/summarize.py" primary "$lab/primary" | diff -u "$lab/results.json" -
```

For trusted reference checks, use the pinned source and a local Debian x86-64 machine with Rust, GCC, Node and a rootless Docker socket at `/var/run/docker.sock`. The image packs only installed tools, libraries and the WASI runner. Each invocation starts a fresh non-root process with an empty 256 MiB temporary filesystem, a read-only root, no network, no host mounts or credentials, no capabilities, per-process memory and CPU limits and wall-clock timeouts. The Node WASI runner runs inside that boundary.

```sh
cargo build --release --locked
python3 -I "$lab/isolate.py" --prepare target/release/blasto
SYNTAX08_DOCKER=1 python3 -I -m unittest discover -s "$lab"
python3 -I "$lab/measure.py" primary references
```

For a fresh local run, follow the [pinned model setup](../../open-model/README.md#how-to-repeat-the-run). Verify Qwen2.5-Coder-1.5B-Instruct Q4_K_M and llama.cpp b8076 against both SHA-256 values there. Use the documented single loopback CPU server with `--no-warmup`. Run `python3 -I "$lab/infer.py" primary answers.jsonl` once in a private workspace outside CI. This is the only step that calls a model. Keep the first 64 rows for reading, next 64 for writing and final 64 for repair.

To replay the archived replies, use each file under [primary](primary/) as input. Inspect **every** code reply before supplying its file digest. After inspection, save new scores separately.

```sh
out=$(mktemp -d)
python3 -I "$lab/measure.py" primary read "$lab/primary/read.jsonl" > "$out/read.jsonl"
for skill in write repair
do
    file="$lab/primary/$skill.jsonl"
    python3 -I "$lab/measure.py" primary "$skill" "$file" \
        --reviewed-sha256 "$(sha256sum "$file" | cut -d' ' -f1)" > "$out/$skill.jsonl"
done
```

Inspect any returned compiler edits and the resulting copies before a second pass. If edits exist, give `measure.py primary write` the first scored writing file, its reviewed digest and `--reviewed-edits`. Use a separate output file. The second pass evaluates only those edits. Inspect actual helper and loop use on passing programs. Compare final records and rerun `summarize.py` on the resulting directory.
