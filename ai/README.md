# Blasto AI · Ask about one missing case

**What should the app show when all five seats are taken?** The class app says **Class full**. The teacher has only set rules for an empty room and two arrivals. The teacher might want a different message or a waiting list. Leave that choice open.

## Try the offline review

Run from the repository root with Node 24. This source preview uses a [handwritten reply](room-reply.json). It makes no model requests, runs no app code and writes no files.

```sh
node ai/propose.mjs ai/room-context.json --review ai/room-review.json ai/room-reply.json
```

Expect a list with one draft for five guests. It includes the question above and no answer. To decide later, copy [the local review file](room-review.json) to a new file, change `"deferred": []` to `"deferred": [{"guests": 5}]` and run the command with the copy in place of `ai/room-review.json`. Expect `[]`. Remove the entry to reconsider it. Deferring a question changes no rules.

For [a shop](../examples/web.blasto), try a second operation.

```sh
node ai/propose.mjs ai/context.json --review ai/review.json ai/reply.json
```

Expect **What should a 500-cent order cost with 100% off?** The person responsible for pricing decides. Try a different suggestion or a catalog item the owner already covered.

```sh
node ai/propose.mjs ai/context.json --review ai/review.json ai/rounding-reply.json
node ai/propose.mjs ai/catalog-context.json --review ai/catalog-review.json ai/catalog-reply.json
```

The shop asks how to round half a cent on a 101-cent order. The catalog returns `[]`. All three item IDs are covered, even the one with no known price. A failed lookup is still an [open question](QUESTIONS.md).

## Draft a specification from decisions

The teacher supplies two numbers. Start with five seats. After two arrivals, show three seats left. Turn [those decisions](room-decisions.json) into a draft with one sentence and one checkable example per decision.

```sh
node ai/define.mjs ai/room-context.json ai/room-decisions.json
```

The command prints a revision 1 specification. It leaves five arrivals undecided. Supply a separate, owner-authored file with the same operation and version, `baseRevision` zero for a new draft and a list of `decisions`. Use `id`, `guests` and `seatsLeft` for the class or `id`, `cents`, `pct` and `totalCents` for the discount. The catalog supports reviewing questions and explaining measurements. It has no decision template.

To try adding [one arrival](room-addition.json), use a [combined checkout](../docs/handoffs/README.md#check-all-three-together) with the trusted Spec checker. Keep the context and `baseRevision` at the current revision. Use a fresh directory for the candidate.

```sh
work=$(mktemp -d)
node ai/define.mjs ai/room-context.json ai/room-addition.json --extend spec/room.json > "$work/candidate.json" &&
node spec/check.mjs "$work/candidate.json" --against spec/room.json --plan
```

Expect `review-needed` and exit 3. The candidate keeps the original examples, adds one guest and increments the revision. The command checks temporary copies with Spec before printing. A different purpose, bounds or revision, repeated inputs or IDs, or more than 64 examples stops the draft. Baselines and formatted drafts can be up to 64 KiB. Contexts and decision files can be up to 8 KiB each.

Keep decisions outside prompts. Reports, model replies and approvals fail the format check. Anyone can type a number into a file. Verify who supplied the decisions and which baseline they reviewed. This command cannot approve a change or update the app.

## Explain what the app did

After two arrivals, did the counter show the three seats the teacher expected? Use a [combined checkout](../docs/handoffs/README.md#check-all-three-together) with Spec. Start with a saved Python report.

```sh
node ai/explain.mjs spec/room.json --target python spec/room-results-v2.json
```

Expect two matches. Each line gives the inputs, the rule and the reported value. To check a proposed change, add the second report as the last argument. Use the same trusted specification and target for both. Keep the checker, runner and decisions outside the edit. Run `node ai/check-workstreams.mjs` to see this comparison on native and WASI. A temporary calculation counts pairs. The original counts each person.

```text
After 2 arrivals, the rule calls for 3 seats left. First report showed 4 seats left. Second report showed 3 seats left. Now matches.
```

The command uses fixed wording and checks both reports with Spec before showing either. It reads version 2 measurements for the class and discount, and version 3 for the catalog. Choose `python`, `blasto-native`, `blasto-wasi`, `blasto-worker` or `blasto-browser` independently. A stale input or wrong target stops the comparison with exit 1. Exit 4 means the last report has a mismatch. Exit 0 means it matched the saved examples.

Keep the explanation local. It contains decisions and observations. A report cannot prove which code ran, when it ran or whether anyone approved the change. Unmeasured cases stay open.

## How the assistant chooses

- Supply one to 64 saved reply files after the local review file. Each file must be regular UTF-8 JSON up to 8 KiB. The tool checks every reply, even a repeat. Invalid files, conflicting uses of a scenario ID, extra fields or a stale revision cause exit 1 with no draft.
- The local file holds the operation, version, revision, up to 64 covered IDs with their inputs and up to 64 deferred inputs. Keep these lists separate from the prompt. A covered ID is reserved. Covered and deferred inputs stay hidden under any name, even if the fields are reordered.
- For the class, prefer a full room, then an empty room. For a positive order, prefer a full discount, then a fraction of a cent, then no discount. For the catalog, consider any uncovered item. Ignore other suggestions. Break ties by scenario ID in ascending order. The result is always an empty list or one draft.

Run `node ai/evaluate.mjs` for 12 synthetic class and shop tasks. Taking the first valid suggestion matched 4. Local review matched 11, including five cases where it stayed quiet. It missed the last-seat reminder. Three invalid replies are checked separately. These tasks helped us improve rounding questions. They cannot predict performance on new examples or tell us whether the questions help real people.

## Where AI fits

```sh
node ai/propose.mjs ai/room-context.json
node ai/propose.mjs ai/room-context.json --reply ai/room-reply.json
node ai/test.mjs
```

The first command prints the prompt a model could receive. A person reviews the context first. Use the exact purpose in the [class](room-context.json), [shop](context.json) or [catalog](catalog-context.json) file. The preview takes the description and limits from the program’s fixed list. It checks the operation, format version and revision. Keep source, logs, credentials, examples and answers out.

Try adding “Two arrivals leave three seats.” to the purpose in a disposable copy. Run the first command on that copy. Expect exit 1, an empty prompt and a short error that omits the note. The same check applies to saved replies and local review. Restore the original wording to continue. A new purpose needs a code review.

The second command checks the shape of a single reply and prints a draft **without checking coverage**. A reply supplies an ID and inputs. The tool builds the question from a fixed template. The third command tests both modes and local selection. Use `--review` to decide what to show. Run `node ai/test-define.mjs` to test the separate decision format.

## Check the draft with Blasto Spec

In a [combined checkout](../docs/handoffs/README.md#check-all-three-together), check the context and covered cases against a trusted Spec revision. A matching number alone cannot establish that a file is current. To pass just the selected proposal to Spec, use a fresh directory and stop if the list is empty.

```sh
work=$(mktemp -d)
node ai/propose.mjs ai/room-context.json --review ai/room-review.json ai/room-reply.json > "$work/list.json" &&
node -e 'const list = require(process.argv[1]); if (list.length !== 1) process.exit(1); console.log(JSON.stringify(list[0]))' "$work/list.json" > "$work/draft.json" &&
node spec/check.mjs spec/room.json --proposal "$work/draft.json"
```

Expect `review-needed` and exit 3. The teacher can answer separately and review a new specification. The current Spec checks numbers. Wording, buttons and waiting lists need their own decisions and checks.

Run `node ai/check-workstreams.mjs` with all three projects, the source-built CLI and Python 3.11 or newer. It compares the measured results with the teacher’s examples. A temporary program that counts pairs instead of people gets the two-arrival case wrong. The original passes the same check. Neither run settles the question about a full class.

The [Spec preview](https://github.com/blasto333/blasto/pull/137) supplies a version 2 plan with IDs and inputs for separate Python and [Blasto runners](https://github.com/blasto333/blasto/pull/138). The integration check compares those cases with the local review file and selects each target independently. It rejects a stale report even if the example ID and expected answer stayed the same. Keep the plan, the baseline differences and both programs’ results out of prompts. Blasto’s version 1 reports still rely on a separately checked mapping between IDs and inputs.

The separate version 3 catalog check uses Python and all four Blasto targets. Swapping a zero price and a missing price must fail two examples. Turning the unknown price into zero must fail one. Keep the decision and the actual result local. The [catalog review file](catalog-review.json) needs only the IDs and inputs.
