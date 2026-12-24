// Offline example for node ai/job_195.mjs. Use the package bounds from
// spec/job_184.py without registering a new operation in the shared reviewer.
import assert from "node:assert/strict";
import { checkId, checkInputs, exact, requireThat } from "./context.mjs";

const cents = { min: 0, max: 65535 };
const items = { min: 1, max: 65535 };
const context = {
  version: 2, operation: "example.unit-price.v1", revision: 1,
  inputs: { a_cents: cents, a_items: items, b_cents: cents, b_items: items },
};

function preview(reply) {
  exact(reply, ["version", "operation", "revision", "scenario", "inputs"]);
  const { version, operation, revision, scenario, inputs } = reply;
  requireThat(version === context.version && operation === context.operation && revision === context.revision,
    "Check the unit-price operation and revision.");
  checkId(scenario);
  checkInputs(context, inputs);
  const { a_cents, a_items, b_cents, b_items } = inputs;
  // Both products fit exactly. Rounding to cents would hide either one-cent change.
  const question = a_cents * b_items === b_cents * a_items
    ? "How should the shop display a tie in unit prices?"
    : "How should the shop display these unit prices?";
  return { inputs, question };
}

// Synthetic saved suggestions. The two neighbors break the tie in opposite
// directions even though all three comparisons round to 33 cents per item.
const header = { version: 2, operation: "example.unit-price.v1", revision: 1 };
const saved = [
  { "scenario": "less", "inputs": { "a_cents": 100, "a_items": 3, "b_cents": 299, "b_items": 9 } },
  { "scenario": "equal", "inputs": { "a_cents": 100, "a_items": 3, "b_cents": 300, "b_items": 9 } },
  { "scenario": "more", "inputs": { "a_cents": 100, "a_items": 3, "b_cents": 301, "b_items": 9 } },
  { "scenario": "swapped", "inputs": { "a_cents": 300, "a_items": 9, "b_cents": 100, "b_items": 3 } },
  { "scenario": "same-total", "inputs": { "a_cents": 100, "a_items": 3, "b_cents": 100, "b_items": 9 } }
];

// Review each suggestion independently. Check the whole preview, including
// the exact wording, so advice cannot slip into the question or a new field.
const previews = saved.map(reply => {
  const draft = preview({ ...header, ...reply });
  const { scenario, inputs } = reply;
  const question = scenario === "equal" || scenario === "swapped"
    ? "How should the shop display a tie in unit prices?"
    : "How should the shop display these unit prices?";
  assert.deepEqual(draft, { inputs, question });
  return draft;
});

// Two mistaken replies pick opposite winners for the very same packages.
// Even the Spec result of 0 is out of place in an input suggestion.
const equal = { ...header, ...saved.find(reply => reply.scenario === "equal") };
const mistaken = [{ ...equal, answer: 1 }, { ...equal, answer: 2 }];
for (const reply of mistaken) assert.throws(() => preview(reply), /Unexpected fields/);
assert.throws(() => preview({ ...equal, expected: 0 }), /Unexpected fields/);
assert.throws(() => preview({ ...equal, question: "Pick a package." }), /Unexpected fields/);
assert.throws(() => preview({ ...equal, inputs: { ...equal.inputs, answer: 1 } }), /Unexpected fields/);
assert.throws(() => preview({ ...equal, inputs: { ...equal.inputs, b_items: 0 } }), /b_items/);
assert.throws(() => preview({ ...equal, revision: 2 }), /operation and revision/);

console.log(JSON.stringify({ rejectedWinnerClaims: mistaken.length, previews }, null, 2));
