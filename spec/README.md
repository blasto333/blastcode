# Blasto Spec

Two people arrive for a five-seat pottery class. The teacher expects **three seats left**. [The class spec](room.json) saves that decision and the starting count of five. Any language can run these examples. A report for three arrivals must fail the check for two, even if the program happens to give the same answer.

## Check a saved result

Run this source preview offline from the repository root with Node 24.

```sh
node spec/check.mjs spec/room.json
node spec/check.mjs spec/room.json --results spec/room-results-v2.json --target python
```

The first command reports `valid` for the file alone. The second checks the [sample report](room-results-v2.json) for the target you chose. Expect `{"state":"examples-match","target":"python","examples":2}`. This covers two cases. It cannot tell you who ran the program or when.

## Measure a program

Here is a [Python example](measure.py). Use Python 3.11+ for this exercise. The migration example and tests also use Python’s standard `sqlite3` module. The checker and the runner are separate programs. The checker never runs code from a file it checks.

```sh
work=$(mktemp -d)
node spec/check.mjs spec/room.json --plan > "$work/plan.json"
python3 -I spec/measure.py < "$work/plan.json" > "$work/report.json"
node spec/check.mjs spec/room.json --results "$work/report.json" --target python
node --test spec/test.mjs
```

Open the plan. It tells the runner to try 0 and 2 guests. The teacher's answers and rule text stay out of it. Python calculates the seats left and returns a report. Both examples should match.

For another language, write a trusted runner that reads the same plan. Choose the program and target outside the data files. Check the operation and compare the declared ranges with the implementation's own limits. Record the actual arguments passed to the program, then its result. Stop on unsupported operations or failed calls. Never fill missing inputs from the spec after a run. Keep one report per target and select the expected target independently when checking it.

## Protect a decision

Compare against the approved spec from a trusted commit. For practice, use a copy.

```sh
work=$(mktemp -d)
cp spec/room.json "$work/candidate.json"
node spec/check.mjs "$work/candidate.json" --against spec/room.json --results spec/room-results-v2.json --target python
```

The copy matches. Change only the second example's `guests` from 2 to 3 in the copy. Repeat the last command. The checker stops before reading the report and asks for review.

```text
Changed example two from (guests=2 → 3) to (guests=3 → 3).
```

Try the old report without `--against` on that copy. It fails with `Different inputs for example two. Report used guests=2, spec requires guests=3.` Run a new plan for the copy and Python returns 2 seats. That is now a **mismatch** with the saved answer of 3. None of these steps updates a decision.

Use `--against` both when making the plan and when checking the report. It also catches changed rules, added or removed cases, units and bounds. Reordering cases or keys has no effect. Review differences locally with `--against` alone. Plans and proposal results omit the old and new answers.

Keep the baseline, checker and runner outside the proposed edit. Separate files alone cannot establish approval. Give each changed decision a fresh revision and have the owner review it before replacing the baseline.

## Leave a question open

```sh
node spec/check.mjs spec/room.json --proposal spec/room-proposal.json
```

[The question](room-proposal.json) asks what the app should show when all five seats are taken. A valid draft always returns `review-needed` with exit 3. A repeated ID, already covered input or stale revision fails validation. Use this check locally. Keep examples, plans and reports out of AI prompts. Treat question text as untrusted data. Only the owner decides the answer.

## Review a new rule

Suppose the teacher wants to record that one arrival leaves four seats. [This sample candidate](room-candidate.json) adds that case as revision 2. It is a review exercise. [Revision 1](room.json) remains the baseline.

```sh
node spec/check.mjs spec/room-candidate.json --against spec/room.json
```

Expect exit 3 and two changes, `Changed revision from 1 to 2.` and `Added one (guests=1 → 4).` Even a matching report for all three examples cannot approve this change. The question about a full class remains open. If a person adopts the new revision, prepare fresh measurements and questions for it. An old draft or report is stale.

## Try a shop and a cart

A $5 order with 20% off costs $4. [The shop](shop.json) uses two inputs. [The cart](cart.json) also records units. Three items at five cents each cost fifteen cents. The cart uses the [migration example](../examples/migration/cart.blasto) with cents chosen for this exercise. Changing cents to dollars needs review even if the numbers stay the same.

```sh
work=$(mktemp -d)
for app in shop cart; do
  node spec/check.mjs "spec/$app.json" --plan | python3 -I spec/measure.py > "$work/$app.json"
  node spec/check.mjs "spec/$app.json" --results "$work/$app.json" --target python
done
```

Expect two matches for the shop and three for the cart. One price question stays open. Half of 101 cents is 50½ cents. [How should the shop round it?](rounding-proposal.json) The current program's choice cannot answer that for the owner.

```sh
node spec/check.mjs spec/shop.json --proposal spec/rounding-proposal.json
```

Expect `review-needed` and exit 3.

## Tell a free sample from an unknown item

A pottery studio sells a mug for $5 and gives away a sample of glaze. Someone asks for the price of an item the studio does not list. [The catalog example](catalog.json) keeps the three answers separate.

| Item | Price in cents | Meaning |
| --- | --- | --- |
| 1 | `500` | The mug costs $5. |
| 2 | `0` | The sample is free. |
| 3 | `{"missing":true}` | The lookup succeeded and found no item. |

```sh
work=$(mktemp -d)
node spec/check.mjs spec/catalog.json --plan | python3 -I spec/measure.py > "$work/catalog.json"
node spec/check.mjs spec/catalog.json --results "$work/catalog.json" --target python
```

Expect three matches. In your copy of the [report](catalog-results.json), replace the last `{"missing":true}` with `0`. Repeat the last command. Expect `mismatch` for `item-3` and exit 4. Changing the spec to agree with this mistake would show `Changed example item-3 from (item=3 → missing) to (item=3 → 0).` when compared with the baseline.

A missing price is a result in its own right. A timeout, a failed query or an unsupported operation must stop the runner without a report. Keep a failed call separate from a successful lookup that found nothing.

## Check a migration

The studio is moving from a price history in SQLite to a Python lookup. The glaze sample once cost 200 cents and is now free. Both programs must still return zero for item 2 and a missing price for item 3. The SQLite example builds a synthetic history in memory, then switches to read-only queries. It opens no external database.

```sh
work=$(mktemp -d)
node spec/check.mjs spec/catalog.json --plan > "$work/plan.json"
python3 -I spec/measure.py --sqlite < "$work/plan.json" > "$work/old.json"
python3 -I spec/measure.py < "$work/plan.json" > "$work/new.json"
node spec/check.mjs spec/catalog.json --compare sqlite "$work/old.json" python "$work/new.json"
```

Expect `examples-match` for three items. To see a migration mistake, change the result for item 2 in the new report to 200. The comparison returns exit 4 and shows this row in `mismatches`.

```json
{"id":"item-2","inputs":{"item":2},"expected":0,"source":0,"candidate":200}
```

If both reports say 200, the check still fails. If only the old program is wrong, the difference is visible for review too. Keep these observations local. A difference tells you which decision to revisit. It cannot approve a change or tell you what a customer saw on a screen.

Use `--compare` with two distinct target IDs, each followed by its report file. Choose the targets yourself. Check against the same trusted spec and use `--against BASE` if that spec may have changed. Both reports must pass validation before any results are displayed. A target name alone cannot prove which program ran.

## File format

- `version` describes each file's format. Use the same `operation` and positive `revision` across a decision, its plan, report and any draft. Keep the operation ID stable when adding examples. Use a new ID for an incompatible interface.
- A spec has a short `purpose`, up to 16 named `inputs`, one `output` and 1 to 64 `examples`. Each range has inclusive `min` and `max` between 0 and 4,294,967,295. Version 2 and 3 specs require a `unit` ID in every range. Version 1 specs omit units. No implicit conversions.
- An example has a unique `id`, a plain-language `rule`, exact named `inputs` and one `expected` result. The checker compares values. It cannot infer rules from prose.
- A plan carries the input and output ranges plus `cases` with just `id` and `inputs`. A measured report carries the ranges, a `target` ID and `results` with `id`, `inputs` and `actual` for every case. Use `--target` for one report or `--compare` for two. Ranges and arguments must match exactly.
- Spec versions 1 and 2 use version 2 plans and measured reports. Their results are integers. A version 3 spec uses a version 3 plan and report. All three files require a boolean `allowMissing` on the output range only. When true, `expected` and `actual` may also be exactly `{"missing":true}`. Null, an omitted value or a marker with extra fields is invalid. Inputs remain integers.
- During migration, version 1 specs still accept [older reports](room-results.json) without `--target`. These check answers by ID alone and warn on stderr. **They cannot detect stale arguments.** Use `--target` to require measured inputs and reject older reports.
- A proposal uses the spec's version, a new `scenario` ID, new `inputs` and a `question`. No answer or approval fields.
- Use UTF-8 JSON files up to 64 KiB. Keep text to one line and 240 characters. Names and IDs start with a lowercase letter and can contain lowercase letters, digits, hyphens and underscores up to 48 characters. Operation IDs also allow periods and can use 64 characters. Extra fields, duplicate keys, decimal notation and repeated example inputs fail.

Choose at most one of `--plan`, `--results REPORT`, `--compare SOURCE_ID SOURCE_REPORT CANDIDATE_ID CANDIDATE_REPORT` and `--proposal DRAFT`. Without `--against BASE`, the checker trusts the current spec.

| Exit | Meaning |
| --- | --- |
| 0 | Valid spec, plan ready or matching answers, depending on the command |
| 1 | Invalid data, incompatible report or command usage |
| 3 | A decision changed or a question is pending |
| 4 | One or both valid reports disagree with a saved answer. See `failed` for one report or `mismatches` for two. |
