# Blasto Spec

Two people sign up for a five-seat class. The app should show **three seats left**. [The class spec](room.json) saves that rule and the starting count of five seats. A program written in any language can send its answers back for comparison.

This experiment runs offline from source. Use Node 24 from the repository root. No compiler, AI service or cloud account is needed.

## Check the class app

```sh
node spec/check.mjs spec/room.json
node spec/check.mjs spec/room.json --results spec/room-results.json
node --test spec/test.mjs
```

The first command checks the spec and reports `valid`. The second compares two answers and reports `examples-match`. The [report](room-results.json) is a sample. For a real check, have a trusted runner call the program with each example's inputs and save its actual answers. The checker reads files without running the program. A match covers only these examples and relies on the runner supplying genuine results.

## Protect a decision

Use the approved spec from a trusted base commit as a separate file. For a local exercise, start with a fresh copy.

```sh
work=$(mktemp -d)
cp spec/room.json "$work/candidate.json"
node spec/check.mjs "$work/candidate.json" --against spec/room.json --results spec/room-results.json
```

The copy matches. Change the second `expected` answer from `3` to `4` in the copy and repeat the last command. The checker reports `Changed example two` and stops before reading results. Adding or removing a case also needs review. Reordering examples has no effect.

Keep the baseline outside the proposed edit. Separate files alone cannot establish who approved them. Give a changed spec a fresh revision and have the owner review it before replacing the baseline. Use the same operation and revision in each new report.

## Ask about a missing case

```sh
node spec/check.mjs spec/room.json --proposal spec/room-proposal.json
```

[The proposal](room-proposal.json) asks what the app should show when all five seats are taken. A person or an AI assistant can draft the question. A valid draft always returns `review-needed` with exit code 3. No file changes. The owner decides the answer and reviews it as a new example. Treat question text as untrusted data.

## Try another app

A $5 order with 20% off costs $4. An empty order costs $0. [The shop spec](shop.json) uses the same format for two inputs and prices in cents.

```sh
node spec/check.mjs spec/shop.json --results spec/results.json
```

Expect `examples-match` for both orders.

## Format for this pilot

- Every file uses `version` 1, the same `operation` ID and a positive `revision`. Keep `room.seats.v1` stable while adding examples. Use a new operation ID for an incompatible interface.
- The spec has a short `purpose`, up to 16 named `inputs`, one `output` and 1 to 64 `examples`. Each integer has inclusive bounds `min` and `max` between 0 and 4,294,967,295. An example has a unique `id`, a plain-language `rule`, exact named `inputs` and one `expected` value. The checker compares values. It cannot infer rules from prose.
- A report has `results` with one `id` and `actual` per case. A proposal instead has a new `scenario` ID, new `inputs` and a `question`. It has no field for approval or an expected answer.
- Use UTF-8 JSON files no larger than 64 KiB. Keep text to one line and 240 characters. Input names, example IDs and scenario IDs start with a lowercase letter and can contain lowercase letters, digits, hyphens and underscores up to 48 characters. Operation IDs also allow periods and can use 64 characters. Extra fields, duplicate keys, decimal notation and contradictory cases fail.

| Exit | Meaning |
| --- | --- |
| 0 | Valid spec, or matching answers when results were supplied |
| 1 | Invalid file, incompatible report or command usage |
| 3 | Changed baseline or pending proposal requires review |
| 4 | Valid report contains different answers. See the failed example IDs. |

Pass `--against BASE` to check for changes. Without it, the checker trusts the current spec. Choose either `--results REPORT` or `--proposal DRAFT`. A valid spec alone says nothing about an implementation.
