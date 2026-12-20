# Blasto AI · Ask about one missing case

**What should the app show when all five seats are taken?** Imagine running a small class. You’ve checked how many seats are left after two guests sign up. An assistant can suggest trying all five. You decide what the app should show.

This source preview works offline with Node 24. It replays a [handwritten reply](room-reply.json). It makes no model requests, runs no app code and changes no project files. Run these commands from the repository root.

```sh
node ai/propose.mjs ai/room-context.json
node ai/propose.mjs ai/room-context.json --reply ai/room-reply.json
node ai/test.mjs
```

The first command prints a prompt. The second prints a draft containing the question above. The third checks valid and invalid replies. A bad reply exits with code 1 and produces no draft.

## Who decides what happens?

1. **The owner** reviews [the context](room-context.json). It contains one operation, its revision, a short purpose and numeric bounds. Keep the purpose free of private information and answers. Never paste source, logs, test cases or credentials into it.
2. **An assistant** can propose an example ID and input values. The saved reply plays that role here. The tool checks the operation and revision, rejects extra fields and constructs the question from the numbers. It accepts no answer or instructions from the reply.
3. **Blasto Spec** checks the draft against the saved examples. A human decides whether the question matters and what result to expect. Keep that decision separate from the current program’s output.
4. **Blasto** runs the seat calculation separately. This preview does not call the compiler.

## Try the handoff

When the Blasto Spec files are available in the same checkout, use a new directory for the draft.

```sh
work=$(mktemp -d)
node ai/propose.mjs ai/room-context.json --reply ai/room-reply.json > "$work/draft.json"
node spec/check.mjs spec/room.json --proposal "$work/draft.json"
```

Expect `review-needed` and exit 3 for this new case. The example stays outside the approved rules.

## Try a second question

For [a shop](../examples/web.blasto), run `node ai/propose.mjs ai/context.json --reply ai/reply.json`. Expect the question **What should a 500-cent order cost with 100% off?**

This preview supports `room.seats.v1` and `shop.price.v1`. The owner must update the revision when the meaning changes and check that the context still matches the approved specification. Matching revision numbers alone cannot confirm that a reply is trustworthy.
