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

Expect **What should a 500-cent order cost with 100% off?** The person responsible for pricing decides.

## How the assistant chooses

- Supply one to 64 saved reply files after the local review file. Each file must be regular UTF-8 JSON up to 8 KiB. The tool checks every reply, even a repeat. Invalid files, conflicting uses of a scenario ID, extra fields or a stale revision cause exit 1 with no draft.
- The local file holds the operation, version, revision, up to 64 covered IDs with their inputs and up to 64 deferred inputs. Keep these lists separate from the prompt. A covered ID is reserved. Covered and deferred inputs stay hidden under any name, even if the fields are reordered.
- For the class, prefer a full room, then an empty room. For a positive order, prefer a full discount, then no discount. Ignore other suggestions. Break ties by scenario ID in ascending order. The result is always an empty list or one draft. These are simple priorities for two examples. They cannot tell whether a question will help a real teacher.

## Where AI fits

```sh
node ai/propose.mjs ai/room-context.json
node ai/propose.mjs ai/room-context.json --reply ai/room-reply.json
node ai/test.mjs
```

The first command prints the prompt a model could receive. A person reviews [the context](room-context.json) first. Use the exact purpose in the [class](room-context.json) or [shop](context.json) file. The preview takes the description and limits from the program’s fixed list. It checks the operation, format version and revision. Keep source, logs, credentials, examples and answers out.

Try adding “Two arrivals leave three seats.” to the purpose in a disposable copy. Run the first command on that copy. Expect exit 1, an empty prompt and a short error that omits the note. The same check applies to saved replies and local review. Restore the original wording to continue. A new purpose needs a code review.

The second command checks the shape of a single reply and prints a draft **without checking coverage**. A reply supplies an ID and inputs. The tool builds the question from a fixed template. The third command tests both modes and local selection. Use `--review` to decide what to show.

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
