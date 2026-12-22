// Offline teacher example, Node 24. Compare the complete prompt from the repo root.
//   node ai/propose.mjs ai/room-context.json > .scratch/room-before
//   node ai/job_039.mjs
//   node ai/propose.mjs ai/room-context.json | cmp .scratch/room-before -
import assert from "node:assert/strict";
import { read, validateContext } from "./context.mjs";
import { review } from "./questions.mjs";

const sample = name => read(new URL(name, import.meta.url));
const context = sample("room-context.json");
validateContext(context);
assert.equal(context.operation, "room.seats.v1");
const room = sample("room-review.json");
const five = sample("room-reply.json");
const four = { ...five, scenario: "last-seat", inputs: { guests: 4 } };
const reminder = "What should the app show when only one seat is left?";

function question(local, replies, remind = false) {
  // Validate the entire batch first. An open full-room question always wins.
  const [selected] = review(context, local, replies);
  if (selected) return selected.question;
  if (remind !== true || local.deferred.some(input => input.guests === 4)) return null;

  // A pause or decision covers every alias. Covered IDs are also reserved.
  if (local.covered.some(row => row.inputs.guests === 4)) return null;
  const suggested = replies.some(({ scenario, inputs }) =>
    inputs.guests === 4 && !local.covered.some(row => row.id === scenario));
  return suggested ? reminder : null;
}

// Same suggestions for two fictional teachers. Only one wants the reminder.
// Each row gives arrivals, deferred counts, default question and opt-in question.
// null means quiet. The numbers identify suggestions, never answers.
const cases = [
  [[4], [], null, 4],
  [[5], [], 5, 5],
  [[4, 5], [], 5, 5],
  [[4], [4], null, null],
  [[5], [5], null, null],
  [[4, 5], [4], 5, 5],
  [[4, 5], [5], null, 4],
  [[4, 5], [4, 5], null, null]
];
const saved = new Map([[4, four], [5, five]]);
const questions = new Map([
  [null, null], [4, reminder], [5, "What should the app show when all five seats are taken?"],
]);
const results = [];
for (const [arrivals, paused, usual, requested] of cases) {
  const replies = arrivals.map(count => saved.get(count));
  const deferred = [...room.deferred, ...paused.map(guests => ({ guests }))];
  const local = { ...room, deferred };
  const standard = question(local, replies);
  const optedIn = question(local, replies, true);
  assert.equal(standard, questions.get(usual));
  assert.equal(optedIn, questions.get(requested));
  assert.equal(question(local, replies.toReversed(), true), optedIn);
  assert.equal(question(local, replies.toReversed()), standard);
  results.push({ arrivals, paused, standard, optedIn });
}

const alias = { ...four, scenario: "another" };
const paused = { ...room, deferred: [...room.deferred, four.inputs] };
const covered = { ...room, covered: [...room.covered, { id: "known", inputs: four.inputs }] };
assert.equal(question(paused, [four, alias], true), null);
assert.equal(question(covered, [alias], true), null);
assert.equal(question(room, [{ ...four, scenario: "two" }], true), null);
assert.throws(() => question(room, [four, { ...five, expected: 0 }], true), /Unexpected fields/);
assert.throws(() => question(paused, [five, { ...four, remind: true }], true), /Unexpected fields/);
assert.deepEqual(context, sample("room-context.json"));
assert.deepEqual(room, sample("room-review.json"));
console.log(JSON.stringify(results, null, 2));
