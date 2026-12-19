# Keep the arrow for function results

**Keep `->`.** With the existing example adapted to each spelling, the local
model wrote 16 complete programs with arrow and none with colon. The one
compiler correction added a seventeenth arrow solution. Colon lost one
reading pair. No repair stayed within the permitted edit. Neither spelling
met the project target of 26/32 in both reading and writing.

| Paired outcome, 32 exercises each | Arrow | Colon | Colon gains | Colon losses | Both pass | Both fail |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Exact reading | 15 | 14 | 0 | 1 | 14 | 17 |
| First builds on both targets | 19 | 1 | 1 | 19 | 0 | 12 |
| First answers with all outputs right | 17 | 1 | 1 | 17 | 0 | 14 |
| Complete first answers | 16 | 0 | 0 | 16 | 0 | 16 |
| Builds after at most one compiler pass | 20 | 1 | 1 | 20 | 0 | 11 |
| Complete after that pass | 17 | 0 | 0 | 17 | 0 | 15 |
| Safe model repairs | 0 | 0 | 0 | 0 | 0 | 32 |
| Exact restorations | 0 | 0 | 0 | 0 | 0 | 32 |

[Results and regression IDs](results.json) · [Reading](reading.jsonl) ·
[Writing](writing.jsonl) · [Compiler runs](writing-runs.jsonl) ·
[Correction](corrections.jsonl) · [Repair](repair.jsonl) · [Repair decisions](repair-runs.jsonl)

### Where the difference came from

* **Writing.** The model saw one matched helper example in the existing cards.
  The request named the result type and required purity. It did not repeat
  the punctuation rule. In the colon condition 24 replies used `->` for
  the required helper, five omitted its result annotation and three omitted
  the helper. Zero used `:` there. With arrow 29 supplied `->` and three
  omitted the helper. These descriptive counts include malformed declarations.
  They measure following the example with this model. They cannot tell us
  whether people would prefer colon.
* **Builds and behavior.** Colon's sole build, mixed/pencilcase, printed
  every answer correctly but omitted `enough`. Arrow lost credit on
  mixed/bestlap for changing parameter names, mixed/seedpackets for a wrong
  signature and calculation, and focus/elevator for unsigned subtraction
  overflow on two inputs. All pass/fail decisions matched across targets.
  The overflow produced different failure details, exit 101 on native and
  1 on WASI. Arrow passed 89 of 160 individual inputs before correction
  and 94 after. Colon passed five both times.
* **Compiler help.** The only suggestion changed the string additions in
  v2/birdcall to `text.join`. A reviewed copy passed all five cases on both
  targets. It preserved both calls and touched only the helper expression.
  Independent source review confirmed actual helper use in every credited
  program. Both mixed/surnames and v2/birdcall called the helper twice with
  inputs in order. Neither surnames answer built. No reply included tests.
* **Reading.** Only cards/race changed correctness. Arrow predicted
  `3 seconds` and colon dropped the unit. The replies for cards/podium
  also differed, but both missed the first line.
* **Repair.** All 32 arrow replies and 31 colon replies included extra
  lines. The remaining colon reply for mixed/library dropped the opening
  brace and retained the damage. All 64 failed the one-line contract before
  compilation. No repair reached behavioral testing. As a separate format
  diagnostic, the first line alone matched the original in 22 arrow replies
  and zero colon replies. No reply was clipped or given partial credit.
  We cannot tell which spelling would be easier to repair given a valid edit.

| First typed result | Reading, arrow vs colon | First writing | After compiler help |
| --- | --- | --- | --- |
| Text | 4 vs 4 of 10 | 2 vs 0 of 12 | 3 vs 0 of 12 |
| Boolean | 3 vs 3 of 5 | 2 vs 0 of 3 | 2 vs 0 of 3 |
| Numeric | 8 vs 7 of 17 | 12 vs 0 of 17 | 12 vs 0 of 17 |

### Uncertainty and cost

The exact two-sided sign test on changed outcomes gives p = 1 for
reading and p < 0.001 for writing before and after the compiler pass.
The descriptive 95% Wilson intervals for complete writing after that pass
are 36–69% with arrow and 0–11% with colon. These calculations treat
pairs as independent. Shared families and the reuse of public tasks make
them optimistic. The negative writing result meets the frozen keep rule.
No repeat was triggered. An independent scorer verified the request hashes,
source use, execution records, repair decisions and totals.

Tokens per success include prompt and answer tokens for failures too.
Reading used 631 with arrow and 673 with colon. Arrow writing used 1,037
before and 976 after compiler help. Colon writing
and both repair conditions had no successes, so their ratios are undefined.
The repair requests and responses cost 6,877 tokens with arrow and 6,759
with colon.

## What changed

[The plan](protocol.json) was [pushed before inference](https://github.com/blasto333/blasto/commit/8d130fec42f3ac3a9a2981a8b375ff346f8caec3)
under the [session 13 protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md).
Both builds use [900e0cb](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a).
The private build changes how the parser reads the result separator and
how `doc` displays it. Both keep `fn`, parameter
colons, types, final expressions, `!pure` where present and route syntax.
The experiment never translates a reply.

Each skill covers all eight helper exercises in each of cards, focus, mixed
and fresh v2. Each set of four suites has 96 other rows outside that group.
Other suites lacked matching blocks of eight reading and eight writing helpers
with pure writing references. No selected source or task matched any of 496
training rows after trimming. Existing examples came from
[reading.txt](../../open-model/contexts/reading.txt) and
[cards.txt](../../open-model/contexts/cards.txt). Writing used only the task
field with a common instruction requiring `!pure`, including for mixed.
Reading used the saved inputs bound by name. A correct prediction had to
match every character with one optional final newline.

Repair reused the 32 reading programs. Each request included the helper
excerpt from cards and a damaged program, with ` ? ` in place of the first
typed result separator. Five programs have additional helpers. The model got
one chance to return the corrected declaration line. Only the separator and
horizontal space directly around it could change. The checker refused edits
outside that region before compilation. A safe repair also had to build and
give the original output on both targets. Exact restoration compares all
bytes of the reconstructed program. This measures a localized syntax fix,
with the location supplied and one saved input per program.

### Checks and limits

* All 64 original pairs produced the saved outputs on 192 inputs per spelling
  per target. Both parsers rejected the opposite spelling in every pair and
  all 64 damaged copies failed parsing. [Reference checks](references.json)
  cover 768 runs. Five additional fixture pairs emitted identical Rust.
  Stock core syntax passed six working examples on native Linux and WASI
  and six expected failures.
* The 32 writing tasks have 160 saved inputs. Completion requires both builds,
  exact output including the final newline for every input, the requested
  signatures and actual helper use, and any inline tests passing on both targets.
  No task required a loop. Two required separate calls for both arguments.
  One compiler suggestion pass is allowed only on a rejected first answer.
  It gets no further model call.
* All 192 requests finished normally. No reply was excluded. Each answer
  began a fresh conversation. Arm order alternated by exercise. The run used one local
  untuned Qwen2.5-Coder-1.5B-Instruct Q4_K_M on a Xeon Platinum 8573C, Linux
  x86-64, with the pinned llama.cpp b8076, seed 42 and temperature zero.
  The response limits were 64, 384 and 96 tokens for reading, writing and
  repair respectively. No training, external inference or public CI inference.
* Every generated source was reviewed before any compilation. Bubblewrap 0.12.0
  gives each process a disposable filesystem and private network and PID
  namespaces. The checkout, credentials and test expectations stay outside.
  The runner caps virtual memory at 3 GiB, CPU at 15 seconds and files at
  32 MiB. Wall limits are 20 seconds for the CLI and 5 per input.
* The seven families overlap across skills. For example, tally and league
  both ask for three times wins plus draws. The public tasks and a single
  model make this exploratory. A change would need an independent repeat on
  fresh families, a compatibility plan and a separate reviewed compiler PR.
  No guides, production files, website, packages or releases changed.

## Audit and repeat

Run from the repository root with Python 3.12. These commands use the saved
evidence only. No model, compilation or generated code execution is involved.

```sh
s=benchmarks/syntax-lab/13
python3 -I "$s/study.py"
python3 -I "$s/test_study.py"
python3 -I "$s/report.py" | diff -u "$s/results.json" -
```

Each skill's JSONL holds one record per request with the frozen request hash,
finish reason, token counts and exact reply. The run files bind execution to
the SHA-256 of the reviewed source or record a rejection before execution.
Failed input indices start at zero.
Reconstruct successful inputs with zero exit status, the saved output plus
one LF and empty stderr unless recorded. The report checks the resulting
hash of the ordered runs. The source review is separate from these checks.

To reproduce the compiler checks on Debian x86-64, use a checkout of the PR
head based on the pinned snapshot, Rust 1.88.0 with `wasm32-wasip1`, GCC,
Node 24.22.3 and Bubblewrap with unprivileged user namespaces enabled.
Inspect the selected fixtures first. Use a fresh directory outside the checkout.

```sh
work=$(mktemp -d)
export RUSTC_SYSROOT=$(rustc --print sysroot)
cargo build --release --locked
python3 -I "$s/dialect.py" "$work/colon"
cargo build --release --locked --manifest-path "$work/colon/Cargo.toml"
a=target/release/blasto
c="$work/colon/target/release/blasto"
python3 -I tests/syntax.py --blasto "$a"
python3 -I "$s/test_dialect.py" "$a" "$c"
python3 -I "$s/test_isolate.py"
python3 -I "$s/check_pairs.py" --reviewed "$a" "$c" | diff -u "$s/references.json" -
```

For a separate local replication only, verify the model and server archives
against [the pinned downloads](../../open-model/README.md#how-to-repeat-the-run).
Use the documented launch command with `--no-cache-prompt --cache-ram 0`.
In a second terminal with the same variables, run
`python3 -I "$s/study.py" --collect "$work/answers"` once.
Package each skill with `python3 -I "$s/measure.py" reading --package "$work/answers"`
and save stdout to a new JSONL file, substituting the skill name.
Never rerun an answer to select a better score.

For local verification of already collected writing and repair replies, use
`python3 -I "$s/measure.py" writing --inspect "$s/writing.jsonl"` and read every
line. Only after safety review, use the same command with `--run` in place of
`--inspect` and add `--arrow "$a" --colon "$c" --reviewed-sha256 DIGEST`
using the digest printed during inspection. Compare stdout with the saved
run file. Repeat for repair. To inspect any compiler proposals, append
`--edits-from "$s/writing-runs.jsonl"` to the writing inspection command.
Verify the edits preserve tests and unrelated code before using that option
with the review digest of the corrected copies. Never run model answers
outside the isolated runner.
