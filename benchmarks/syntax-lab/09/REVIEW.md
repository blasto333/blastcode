# Session 09 · Keep the current choice expression

**Keep `if ready { a } else { b }` for now.** The local untuned Qwen2.5-Coder 1.5B model lost three
correct predictions with `ready ? a : b` and gained none. Both missed the
26/32 reading and writing targets. The [frozen rule](protocol.json) calls for keeping `if`
if either target is missed. This small exploratory comparison does not establish that one
spelling is intrinsically easier.

| First answer on 32 pairs | `if` | `?:` | Gained with `?:` | Lost with `?:` |
|---|---:|---:|---:|---:|
| Exact printed output | 19 | 16 | 0 | 3 |
| Whole program built on both targets | 0 | 0 | 0 | 0 |
| Correct complete program, unaided | 0 | 0 | 0 | 0 |
| Safe repair with all behavior restored | 1 | 0 | 0 | 1 |
| Byte-exact restoration of the expression | 1 | 0 | 0 | 1 |

[Records](records.jsonl) contain untrusted, unmodified answer text, message hashes,
token counts and per-attempt checks. [Results](results.json) include every paired
gain and loss, family counts, intervals and token costs. [Inspection](inspection.json)
binds our manual checks to these replies. There were no compiler-only edits,
retries or live repairs.

## What changed in the answers

**Reading.** Both were correct on 16 exercises and wrong on 13. Only `if`
got the other three right. With `?:`, Qwen returned `3` for `3 seconds`
(cards, race), `bun` for `1 bun` (mixed, pastries), and the wrong deadline
`noon tomorrow` for `sunset` (mixed, rental). The first two are output
omissions. We cannot attribute all three to misunderstanding the condition.
The nested scoreboard and zero-plate calculation were correct on both sides.

Wilson 95% intervals span 42–74% for `if` and 34–66% for `?:`. Only three
pairs disagree (two-sided exact sign p = 0.25). Related public tasks weaken
the independence assumption. The 32 reading exercises cover six broad families.
The 32 writing exercises cover seven and also supply the repairs. There are
64 distinct exercises, with no independent holdout. The reading losses alone rule
out a second model run under this plan.

**Writing.** Every reply wrapped the program in Markdown. Both parsers
rejected the first line of each file. The frozen scoring rule leaves fences
in place, so no answer reached execution. The zeroes measure a source-only
delivery failure. They tell us little about compiling the intended program.

We also inspected which forms appeared in the text, without changing or
rescoring any answer. Twenty-six pairs were byte-identical. Neither group
used `?:` even once. Of 32 requests for `if`, six showed an `if` value,
25 used statements and one used neither. The corresponding counts when
asked for `?:` were seven, 23 and two. Both postage replies chose values
in two separate steps. Both admission replies dropped the passholder
requirement. All requested helpers were called in the text, but both
dogwalk replies omitted the required space. No selected request required
a loop. No generated program reached its saved input checks.

**Repair.** We replaced the whole value choice with `?body` in both
copies. Each pair saw identical damaged code, task and diagnostic, with
only the syntax example and instruction varying. We allowed one expression.
Sixty-one replies returned fenced programs. One more returned a statement
containing prints. We rejected all 62 before compilation. A comma inside
an arm of the `if` reply for inbox failed parsing. Only the `if` reply for
greenhouse exactly restored the expression, leaving every protected byte
unchanged. It printed the required result at 39, 40, 58, 65 and 66 on
both targets. None of the 32 ternary requests restored behavior. The
one discordant pair gives p = 1.00. With one success in 32 the Wilson
interval is 0.6–15.7%, and with zero in 32 it is 0–10.7%.

Twenty-six pairs were byte-identical. Two ternary replies used `?:` inside
complete programs (focus laundry and fresh magicword). Extracting just the
choice would have exceeded the allowed processing. The second also ignored
the requirement to compare text without regard to case.

The copies had no inline tests. The saved input cases and expected
outputs stayed outside the model requests and edit region. No tests or
checks changed. This measured compliance with a narrow replacement
request. It gives little evidence about debugging or valid alternatives.

## Parentheses and cost

The alternative binds below `||` and associates to the right. Arithmetic on
a whole choice needs grouping. A choice in the false arm can nest without
parentheses. To measure this in existing exercises, we inlined side-effect-free calculations that cannot trap
on both sides. Carwash, bridge and matinee add one required pair each for
`?:`. Scoreboard nests the winner decision in the false arm. Postage
nests a choice in each arm, grouping the one under addition for `?:`.
We checked the five originals too. No exercise counted twice within a skill.

| Skill | Prompt + answer tokens, `if` | Prompt + answer tokens, `?:` | Parenthesis pairs, `if` / `?:` |
|---|---:|---:|---:|
| Read | 9,063 + 129 | 8,952 + 129 | 111 / 114 |
| Write | 22,902 + 1,723 | 22,614 + 1,643 | 108 / 109 |
| Repair | 23,918 + 1,550 | 23,630 + 1,599 | 98 / 102 |

Counts include calls and signatures in the reading stimuli or code replies,
excluding strings and comments. Among the same 16 correct predictions the
corresponding source counts are 45 and 47. Including failed attempts, each
correct reading cost 484 tokens with `if` and 568 with `?:`. The one safe
repair cost 25,468 tokens across the `if` arm. Tokens per success are
undefined for writing and for ternary repair.

## Controls and scope

We followed the [shared protocol](https://github.com/blasto333/blasto/blob/56f31debff0de19be12265c1f33cfac3e9c2ea23/benchmarks/syntax-lab/README.md)
and [froze the plan](https://github.com/blasto333/blasto/commit/9b2ad1266ae9dbda836b0a81c95ea2155105026f)
before inference. We selected ordinary value choices in existing open-model
exercises before consulting scores. From 35 eligible readings and 76 eligible
writings we took 32 of each, with exclusions in the plan. We excluded training
files and checked for exact source or task overlap against all 496 training
rows. The 192 fresh, independent requests used the existing named-input and
short writing materials. The matched writing example and syntax instruction
changed only the choice spelling. No exercise tests, saved answers or intact
reference solutions entered the requests. The local server returned all
192 answers without truncation or prefix reuse. We inspected all 128 code
replies before scoring, including an independent pass over their syntax
and the repair boundaries.

The [research patch](choice.patch) applies only to an exported copy of
[the pinned compiler and exercises](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a).
Both parsers emit a lazy Rust conditional with the same branch typing.
Statements and checked bindings keep their spelling. Each parser rejected
all 64 opposite renderings. Each spelling passed 197 saved inputs per target
(32 reading, 165 writing) on native Linux and WASI. Both diagnosed the
same 32 damaged copies. Separate [parser controls](semantics.py) cover
nesting in both arms and the condition, grouping, short-circuiting, traps
in selected and unselected arms, invalid types, guards and malformed choices.

The unmodified compiler passed syntax v1. The experiment rejects the existing
`guest` choice as expected. In a disposable copy, changing just that expression
to `allowed ? name : "Waitlist"` passed all six programs and six negative
cases. An incompatible replacement would require migration, independent
unseen exercises and separate review. The current reference, examples,
packaging and website still describe the stock compiler. No production
files, guides, packages or live site changed.

## Reproduce or audit

Start from the repository root with the study committed at HEAD. Main has
advanced since the branch started. Export the original generator and data
even if replaying after later changes. These commands read saved replies
as data only and need no model or compiler.

```sh
work=$(mktemp -d)
snapshot=900e0cbce6f309ec62406faf692cfc38e03b9f2a
mkdir "$work/study"
git archive "$snapshot" | tar -x -C "$work/study"
git archive HEAD benchmarks/syntax-lab/09 | tar -x -C "$work/study"
repo=$PWD
cd "$work/study/benchmarks/syntax-lab/09"
python3 -IB plan.py
python3 -B test_score.py
python3 -B audit.py
python3 -IB summarize.py records.jsonl "$work/results.json"
cmp results.json "$work/results.json"
```

For a compiler replay use a clean checkout of the PR, Rust 1.94.0 with
`wasm32-wasip1`, GCC, Node 24.22.3, Python 3.12.14 and Bubblewrap 0.12.0 on
Linux x86-64 with user namespaces. Keep the toolchains outside the sandbox's
temporary files. The two compiler trees come from the same archive.

```sh
lab=$PWD
for variant in if ternary; do
    mkdir "$work/$variant"
    git -C "$repo" archive "$snapshot" | tar -x -C "$work/$variant"
    (
        cd "$work/$variant"
        if [ "$variant" = ternary ]; then git apply "$lab/choice.patch"; fi
        cargo build --release --locked
    )
done
a="$work/if/target/release/blasto"
b="$work/ternary/target/release/blasto"
python3 -B semantics.py "$a" "$b"
python3 -B references.py "$a" "$b"
```

Read every answer before replaying code. Check the helper calls, result
expressions, protected regions and reasons in `inspection.json`. Only after this
review, on a disposable machine with offline namespaces available, run the
following. Keep untrusted replies out of CI. Never run the binaries directly.

```sh
for skill in read write repair; do
    python3 -B score.py "$skill" records.jsonl "$work/$skill" --reviewed --compilers "$a" "$b"
done
cat "$work/read" "$work/write" "$work/repair" > "$work/replayed"
cmp records.jsonl "$work/replayed"
```

The scoring driver checks frozen messages and each inspected code batch hash. It
supplies only the source, tools and required system libraries to compilation.
Each command uses a fresh network namespace, empty inherited environment,
read-only mounts and bounded temporary storage. Main runs see only runtime
libraries, the artifact and, on WASI, Node and the pinned runner. CPU limits
are 20 seconds for compiler commands and 3 seconds for each main run. Wall
limits add two seconds. Native main gets 512 MiB of address space, Node and
the compiler 3 GiB. Runtime output is limited to 64 KiB per stream. The
harness has no host fallback. On this machine the outer sandbox needed to
permit namespace creation. The first reference pass hit a process limit from
unreaped namespace helpers. We added child reaping and set a bounded
per-user limit of 768 before scoring any generated code.

### Original inference

The [model setup](../../open-model/README.md#how-to-repeat-the-run) supplies
the exact weights and llama.cpp archive. Check their SHA-256 values against
`protocol.json`. We used an AMD EPYC 9V74 CPU and llama.cpp b8076
(`d61290111`), with no adapter. The following records the single run.
Use saved records for auditing. No rerolls or alternate prompts.

```sh
python3 -IB plan.py "$work/requests.json"
# With llama-server on PATH and qwen.gguf pointing to the verified model
llama-server -m qwen.gguf -c 4096 -np 1 -t 4 -ngl 0 --host 127.0.0.1 --port 18437 \
  --no-webui --alias qwen2.5-coder-1.5b-instruct --offline --no-cache-prompt
# In another shell in this directory with the same work path
python3 -I infer.py "$work/requests.json" "$work/answers.jsonl" \
  --sha256 89e51bb94d327138de2d4b6f3760d51ae34d7dd6c84d9742f7c609dc9b14cd48
```
