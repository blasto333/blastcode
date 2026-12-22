// Offline example for room.check-in.v1. All three actions take empty inputs.
// The teacher's question about an accidental refresh stays open.
import assert from "node:assert/strict";
import { isDeepStrictEqual as same } from "node:util";

const sessions = [
  { "id": "arrival", "initial": { "guests": 0 }, "actions": ["check-in", "undo", "check-in", "reset"] },
  { "id": "correction", "initial": { "guests": 0 }, "actions": ["check-in", "check-in", "undo", "reset"] }
];

// Synthetic saved suggestions identify a point in a session. No answers,
// question text or teacher decisions come from a reply.
const savedReplies = [
  {
    "version": 4, "operation": "room.check-in.v1", "revision": 1,
    "initial": { "guests": 0 },
    "steps": [
      { "action": "check-in", "inputs": {} },
      { "action": "undo", "inputs": {} },
      { "action": "check-in", "inputs": {} }
    ]
  },
  {
    "version": 4, "operation": "room.check-in.v1", "revision": 1,
    "initial": { "guests": 0 },
    "steps": [
      { "action": "check-in", "inputs": {} },
      { "action": "check-in", "inputs": {} },
      { "action": "undo", "inputs": {} }
    ]
  }
];

function historyAt({ initial, actions }, step) {
  assert.ok(Number.isInteger(step) && step > 0 && step <= actions.length);
  return {
    version: 4, operation: "room.check-in.v1", revision: 1,
    initial: { ...initial },
    steps: actions.slice(0, step).map(action => ({ action, inputs: {} })),
  };
}

const labels = { "check-in": "Check in", undo: "Undo", reset: "Reset" };
function review(session, step, reply, deferred) {
  const here = historyAt(session, step);
  if (!same(reply, here)) throw new Error("Saved reply does not match this class history.");
  if (deferred.some(previous => same(previous, here))) return [];
  const path = here.steps.map(call => labels[call.action]).join(" → ");
  return [`After ${path}, what should happen to the count if the page refreshes?`];
}

// Check the observations independently. They never decide which question to hide.
function counts({ initial, actions }) {
  let guests = initial.guests;
  return actions.map(action => {
    if (action === "reset") guests = 0;
    else if (action === "check-in" && guests < 5) guests++;
    else if (action === "undo" && guests > 0) guests--;
    else throw new Error("Unavailable action in the example.");
    return guests;
  });
}

const [arrival, correction] = sessions;
const [checkIn, undo] = savedReplies;
assert.deepEqual(counts(arrival), [1, 0, 1, 0]);
assert.deepEqual(counts(correction), [1, 2, 1, 0]);

const afterCheckIn = historyAt(arrival, 3);
const afterUndo = historyAt(correction, 3);
assert.deepEqual(review(arrival, 3, checkIn, [afterCheckIn]), []);
assert.deepEqual(review(correction, 3, undo, [afterUndo]), []);
const askUndo = review(correction, 3, undo, [afterCheckIn]);
const askCheckIn = review(arrival, 3, checkIn, [afterUndo]);
assert.equal(askUndo.length, 1);
assert.equal(askCheckIn.length, 1);
assert.match(askUndo[0], /^After Check in → Check in → Undo,/);
assert.match(askCheckIn[0], /^After Check in → Undo → Check in,/);

// Another arrival before Reset cannot reopen the earlier question.
const longer = { ...arrival, actions: ["check-in", "undo", "check-in", "check-in", "reset"] };
assert.deepEqual(review(longer, 3, checkIn, [afterCheckIn]), []);

// The first arrival is shared. Changing the name or later actions cannot
// reopen it, but reaching one guest again later is a different question.
const first = { ...checkIn, steps: checkIn.steps.slice(0, 1) };
const later = [historyAt(arrival, 1)];
assert.deepEqual(review(correction, 1, first, later), []);
assert.deepEqual(review(arrival, 3, checkIn, later), askCheckIn);
assert.equal(review(arrival, 1, first, [afterCheckIn]).length, 1);

// Keep the same step, last action and count. Vary an earlier action, then
// vary only the starting count, which the intermediate Reset erases.
const restart = { ...arrival, actions: ["check-in", "reset", "check-in", "reset"] };
const occupied = { ...restart, initial: { guests: 1 } };
assert.deepEqual(review(arrival, 3, checkIn, [historyAt(restart, 3)]), askCheckIn);
assert.equal(review(restart, 3, historyAt(restart, 3), [historyAt(occupied, 3)]).length, 1);

// A mistaken reply must be rejected even when the question is deferred.
const wrongInputs = structuredClone(checkIn);
wrongInputs.steps[0].inputs = { guests: 1 };
for (const wrong of [undo, first, wrongInputs, { ...checkIn, revision: 2 }, { ...checkIn, answer: 3 }]) {
  assert.throws(() => review(arrival, 3, wrong, [afterCheckIn]), /does not match/);
}

console.log("Both sessions reach 1 guest at step 3 and end with 0 after Reset.");
console.log("Check in deferred.", askUndo[0]);
console.log("Undo deferred.", askCheckIn[0]);
