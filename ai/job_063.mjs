// Offline shop example. Only the IDs and inputs of a hypothetical revision
// are needed here. No pricing decision is made or saved.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { validateContext } from "./context.mjs";
import { review } from "./questions.mjs";

const sample = name => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
const context = sample("context.json");
const original = sample("review.json");
const full = sample("reply.json");
const rounding = sample("rounding-reply.json");
validateContext(context);

const first = review(context, original, [rounding, full]);
assert.deepEqual(first, [{ ...full, question: "What should a 500-cent order cost with 100% off?" }]);

// These two other pauses share just one input each with the question.
const nearby = { cents: 501, pct: 100 };
const regular = { cents: 500, pct: 0 };
const paused = { ...original, deferred: [...original.deferred, nearby, full.inputs, regular] };
assert.deepEqual(review(context, paused, [full]), []);
const alternative = review(context, paused, [full, rounding]);
assert.deepEqual(alternative, [{
  ...rounding, question: "How should the shop round half a cent when a 101-cent order is 50% off?",
}]);

// The new case has a different ID and reversed input keys. Rebuild coverage
// from the candidate's cases and keep every pause still outside that coverage.
const { examples, ...brief } = sample("../spec/shop.blastospec");
assert.deepEqual(brief, context);
const cases = examples.map(({ id, inputs }) => ({ id, inputs }));
assert.deepEqual(original.covered, cases);
const addition = { id: "comped", inputs: { pct: 100, cents: 500 } };
assert.notEqual(addition.id, full.scenario);
const next = { ...context, revision: context.revision + 1 };
validateContext(next);
const covered = [...cases, addition];
const refreshed = {
  ...paused, revision: next.revision, covered,
  deferred: paused.deferred.filter(pair => !covered.some(row => isDeepStrictEqual(row.inputs, pair))),
};
assert.deepEqual(refreshed.deferred, [...original.deferred, nearby, regular]);

// Fresh synthetic replies for revision 2. The old saved reply stays stale.
const header = { version: 1, operation: "shop.price.v1", revision: 2 };
const suggestions = [
  { "scenario": "full", "inputs": { "cents": 500, "pct": 100 } },
  { "scenario": "free", "inputs": { "pct": 100, "cents": 500 } },
  { "scenario": "second", "inputs": { "cents": 501, "pct": 100 } },
  { "scenario": "regular", "inputs": { "cents": 500, "pct": 0 } },
  { "scenario": "rounding", "inputs": { "cents": 101, "pct": 50 } }
];
const replies = suggestions.map(row => ({ ...header, ...row }));
const [sameName, alias] = replies;
const hidden = replies.slice(0, -1);
const ask = batch => review(next, refreshed, batch);
for (const reply of hidden) assert.deepEqual(ask([reply]), []);
assert.deepEqual(ask(hidden), []);
const repeats = ask([sameName, alias]);
assert.deepEqual(repeats, []);
const expected = [{ ...alternative[0], revision: next.revision }];
const selected = ask(replies);
assert.deepEqual(selected, expected);
assert.deepEqual(ask(replies.toReversed()), expected);

// Invalid input must fail the whole review, even after a useful suggestion.
assert.throws(() => review(next, paused, replies), /operation and revision/);
assert.throws(() => review(next, { ...refreshed, deferred: paused.deferred }, replies), /Repeated inputs/);
assert.throws(() => ask([...replies, full]), /operation and revision/);
assert.throws(() => ask([...replies, { ...alias, answer: 0 }]), /Unexpected fields/);
assert.throws(() => ask([...replies, { ...alias, inputs: nearby }]), /different inputs/);

console.log(JSON.stringify({
  before: {
    revision: original.revision, scenario: full.scenario,
    question: first[0].question, deferred: paused.deferred,
  },
  after: {
    revision: refreshed.revision, newlyCovered: addition, deferred: refreshed.deferred,
    checkedNames: [sameName.scenario, alias.scenario], repeats,
    nextQuestion: selected[0].question,
  },
}, null, 2));
