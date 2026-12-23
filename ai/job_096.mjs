// Offline shop example. Use Node 24 or Node 20 with --harmony-json-parse-with-source.
import assert from "node:assert/strict";
import { read, validateContext } from "./context.mjs";
import { review } from "./questions.mjs";

const sample = name => read(new URL(name, import.meta.url));
const context = sample("context.json");
validateContext(context);
const local = sample("review.json");
const saved = sample("rounding-reply.json");

// At 1% off, the discounts are 1.49, 1.50 and 1.51 cents. This also
// catches a template that mistakes a 50% discount for the tie condition.
const order = cents => ({ ...saved, scenario: "order-" + cents, inputs: { cents, pct: 1 } });
const cases = [
  [49, order(149), "How should the shop round the price of a 149-cent order with 1% off?"],
  [50, order(150), "How should the shop round half a cent when a 150-cent order is 1% off?"],
  [51, order(151), "How should the shop round the price of a 151-cent order with 1% off?"],
  [50, saved, "How should the shop round half a cent when a 101-cent order is 50% off?"],
];

// Review one reply at a time so ranking cannot hide a neighboring case.
const lines = cases.map(([remainder, reply, question]) => {
  const { cents, pct } = reply.inputs;
  assert.equal(cents * pct % 100, remainder);
  const drafts = review(context, local, [reply]);
  // Check the whole draft to catch advice in the wording or an added answer field.
  assert.deepEqual(drafts, [{ ...reply, question }]);

  const paused = { ...local, deferred: [...local.deferred, reply.inputs] };
  assert.deepEqual(review(context, paused, [reply]), []);
  assert.throws(() => review(context, local, [{ ...reply, expected: 0 }]), /Unexpected fields/);
  return `${remainder}/100 cent · ${drafts[0].question}`;
});
console.log(lines.join("\n"));
