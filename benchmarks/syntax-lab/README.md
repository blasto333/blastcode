# Blasto syntax experiments

Which way of writing a program is easiest for a model to read, write and repair? Start with the same job and change one rule. If a model prints five dashes instead of three, the program still fails even if it compiles.

[Watch experiment PRs](https://github.com/blasto333/blasto/pulls?q=is%3Apr+%22%5BSyntax%22+in%3Atitle+sort%3Aupdated-desc) · [Current syntax](../../docs/language/syntax.md) · [Model setup](../open-model/README.md#how-to-repeat-the-run)

## Who decides what a missing value means?

Blasto should require the app's author to decide what happens when a value may be missing. For example, a store might hide an unavailable product or ask for help. An automatic repair must never invent a zero price to silence an error. Preserve existing checks and explicit choices. If the intended behavior is unclear, report it for review and leave the code unchanged. This is a design requirement for the experiments. The current compiler can still stop a calculation on an out-of-range index.

## Common rules

These are experiments. Only the reviewed compiler defines Blasto. See the coordinator’s [first comparison of final expressions and explicit returns](return/REVIEW.md). Preserve current behavior throughout. In Blasto projects that opt into repair, verified low-risk changes may go to a working branch. Require human approval before sensitive edits and before any deployment. These research sessions only measure repairs on copies. Leave language expansion, new learning guides, training, releases and changes to the public website for later.

1. Use the [same compiler and data snapshot](https://github.com/blasto333/blasto/tree/900e0cbce6f309ec62406faf692cfc38e03b9f2a) for measurements. Start each PR branch from current `main`. Keep experimental parsers and local builds separate. Commit research only in `benchmarks/syntax-lab/NN/`, including its own `REVIEW.md`. Follow AGENTS.md for review. Leave shared files to the coordinator.
2. Use up to six subagents for separate jobs when available. Divide the work into selecting existing tasks, implementing the alternative, checking equivalent behavior, local inference, independent scoring and checking the conclusions. One parent coordinates. Avoid duplicate tasks, shared writes and multiple copies of the same model.
3. Reuse existing exercises from [open-model](../open-model/). Select by relevant syntax before looking at scores. Keep training rows out. Freeze IDs, source hashes, prompts, branches, expected behavior and scoring in `protocol.json`. Keep answers, tests, other sessions’ outputs and reference solutions out of model requests. Reused public tasks are exploratory. Count related task families and use different families for confirmation.
4. Pin the [local untuned Qwen model](../open-model/README.md#how-to-repeat-the-run), seed 42, temperature 0, one independent answer per condition, identical budgets and matched examples from existing materials. Change only the relevant syntax and matching instructions. Record versions and token counts. Require both parsers to reject the other spelling for the feature under study where applicable. Any translator must be narrow and reject ambiguous input. Avoid changing multiple rules at once. No paid calls or secrets.
5. For reading, score exact printed output with one optional final newline. For writing, count builds and correct complete programs separately, checking signatures, required helper use, loop behavior and all saved inputs. For repair, corrupt the same spot in both variants, give the same information and allow one attempt. Count a fix only if it restores the required behavior and leaves protected code and tests intact. Report exact restoration separately. Always separate first answers, compiler-only edits and model-assisted repairs.
6. Inspect generated code before compiling. Use an isolated disposable environment without network access or credentials, bounded resources and timeouts. Run checked Blasto programs on native Linux and WASI. Do not execute untrusted replies on a host with access to the repository or secrets. Do not weaken safety, rewrite expected answers or ignore build failures. Keep failed and unfinished answers in the denominator. If a tool is unavailable, report exactly what could be checked. Never invent scores.
7. Publish `results.json` and enough synthetic records or reproducible instructions to audit the numbers. Include counts, paired gains and losses, regressions, tokens per success, excluded cases and reasons. Aim for 32 distinct suitable cases per skill where available. Report the actual sample size and uncertainty. One exercise run through three guides is still one exercise. No conclusion from a single lucky run.
8. Push the frozen plan early, then the first measurements, then the audited result to one PR. Title it `[Syntax NN] <decision>`. Use a draft for work in progress and mark it ready when complete. Resolve substantive feedback with evidence. Never self-merge, trigger a release, deploy, use auto-merge or modify production. If a branch or PR already exists, check its owner and skip duplicate work.

## Finish line

Reach a defensible decision to **keep**, **advance for independent confirmation**, or **defer**. Work through the first paired comparison and, when evidence supports it, a predeclared repeat on disjoint examples or another available local model. Stop if the result is negative, data is insufficient, or a real blocker prevents further work. Never repeat the same cases until a score looks good.

The current project target is at least 26 of 32 on reading and writing separately, with at most one compiler correction for writing. Also report entirely unassisted writing. Repair needs its own result. A small pilot cannot establish superiority. Before a proposed change enters the compiler, require a repeat on previously unseen examples, preserved safety, unchanged behavior across targets, a compatibility plan and a separate reviewed PR. Only after that decision should examples and guides change.

## Session prompts

Start one Cloud chat per number. Copy the entire block for that session. Start 01, 02, 10, 12, 15 and 16 first if capacity is limited. The 16th session compares languages. Its scores stay separate from the spelling experiments.

### 01 · Show the output directly

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 01. Use a separate branch codex/syntax-01 from current main. Only commit in benchmarks/syntax-lab/01/.

Compare print("Seat ", n) with print("Seat {n}") for simple names. Keep punctuation, quoting, Unicode, escape rules and newlines exact. Reject ambiguous braces. Measure missing spaces and extra lines.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 01] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 02 · Text calls

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 02. Use a separate branch codex/syntax-02 from current main. Only commit in benchmarks/syntax-lab/02/.

Compare text.trim(name) with name.trim() for the same fixed, existing text operations. Preserve argument order and exact case rules. Check collisions with declared helpers and chains.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 02] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 03 · Function keyword

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 03. Use a separate branch codex/syntax-03 from current main. Only commit in benchmarks/syntax-lab/03/.

Compare fn with function alone. Keep parameters, braces, types, return style and purity markers identical. Check whether the model invents unrelated JavaScript.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 03] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 04 · Type names

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 04. Use a separate branch codex/syntax-04 from current main. Only commit in benchmarks/syntax-lab/04/.

Compare str and bool with string and boolean, preserving numeric names and all value ranges. Report text and boolean results separately and count mixed spellings.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 04] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 05 · Mutable values

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 05. Use a separate branch codex/syntax-05 from current main. Only commit in benchmarks/syntax-lab/05/.

Compare let mut total = 0; with var total = 0; for mutable locals only. Keep let immutable and require the same explicit mutation permissions.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 05] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 06 · Updating a value

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 06. Use a separate branch codex/syntax-06 from current main. Only commit in benchmarks/syntax-lab/06/.

Compare total = total + n; with total += n; for plain mutable locals only. Count exact updates, type errors and accidental overwrites. Keep evaluation order and overflow checks. Exclude *=, handled separately.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 06] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 07 · Statement endings

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 07. Use a separate branch codex/syntax-07 from current main. Only commit in benchmarks/syntax-lab/07/.

Compare required statement semicolons with newline termination on an unambiguous one-statement-per-line subset. Preserve expression results, comments and strings. Count missing delimiters and accidental line joins.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 07] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 08 · Conditions

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 08. Use a separate branch codex/syntax-08 from current main. Only commit in benchmarks/syntax-lab/08/.

Compare if ready { ... } with if (ready) { ... } alone. Keep booleans, operators, branches and braces identical. Include nested choices.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 08] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 09 · Choosing a value

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 09. Use a separate branch codex/syntax-09 from current main. Only commit in benchmarks/syntax-lab/09/.

Compare if ready { a } else { b } with ready ? a : b as expressions only. Preserve branch laziness, precedence and result types. Include nested choices and account for parentheses.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 09] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 10 · Loop bounds

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 10. Use a separate branch codex/syntax-10 from current main. Only commit in benchmarks/syntax-lab/10/.

Compare start..stop with range(start, stop) in for loops. Both exclude stop. Include empty ranges, nonzero starts and single iterations. Track off-by-one errors.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 10] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 11 · List loops

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 11. Use a separate branch codex/syntax-11 from current main. Only commit in benchmarks/syntax-lab/11/.

Compare for item in items with for item of items. Change only the connecting word for list traversal. Preserve ordering, mutation restrictions, break and continue. Count index-versus-value confusion.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 11] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 12 · Helper purity

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 12. Use a separate branch codex/syntax-12 from current main. Only commit in benchmarks/syntax-lab/12/.

Compare fn cost(...) -> u32 !pure with pure fn cost(...) -> u32. Keep the same restrictions and helper body. Track missing markings, unused helpers and accidental side effects.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 12] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 13 · Function result types

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 13. Use a separate branch codex/syntax-13 from current main. Only commit in benchmarks/syntax-lab/13/.

Compare fn cost(n: u32) -> u32 with fn cost(n: u32): u32. Keep fn, type spellings, result expressions and purity markers fixed. Include helpers returning text and booleans.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 13] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 14 · Missing list items

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 14. Use a separate branch codex/syntax-14 from current main. Only commit in benchmarks/syntax-lab/14/.

Compare if let item = items[i] with if let item = items.get(i) in the checked access form only. Keep the identical missing-item branch and index rules. Reject a silent default or a crash where a fallback is required.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 14] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 15 · Repair just the damaged part

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 15. Use a separate branch codex/syntax-15 from current main. Only commit in benchmarks/syntax-lab/15/.

Compare whole-function replacement with replacement of one compiler-identified expression. Use the same broken source and diagnostic and the same final allowed edit region. Count exact fixes, behavior, collateral edits and tokens. Use temporary copies. No live repair, changes to checks, model access to answers or PR automation.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 15] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```

### 16 · Independent language comparison

```text
Work on blasto333/blasto. Follow AGENTS.md. Use the shared protocol at commit 1c9c13bcc2dc12fad447468d488219bc1e8278aa in benchmarks/syntax-lab/README.md, session 16. Use a separate branch codex/syntax-16 from current main. Only commit in benchmarks/syntax-lab/16/.

Compare unchanged Blasto with Python, TypeScript and Rust on identical existing problems. Use equivalent typed wrappers, identical I/O, same budgets and matched context. Report whole-program overhead separately from function logic. Run Blasto on native and WASI and each other language on its normal runtime. Require TypeScript type checking. Separate language differences from compiler assistance. This is the baseline study, not a new Blasto dialect.

Make this your goal. Use up to six subagents in parallel as available. Keep working until you can recommend keep, advance or defer with paired evidence for reading, writing and safe repair, or identify a concrete blocker. Freeze the plan before inference. Use existing exercises, local models only, and no new language guides or production changes. Push milestones to one [Syntax 16] PR, mark it ready after independent review and report its link. Do not merge, deploy or release.
```
