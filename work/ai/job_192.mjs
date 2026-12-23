// Offline prime review. These synthetic answers stay separate from input-only proposals.
import assert from "node:assert/strict";
import { exact } from "./context.mjs";

const examples = [
  { "number": 2, "prime": true },
  { "number": 1, "prime": false }
];

const savedReplies = [
  { "number": 1, "prime": true },
  { "number": 1, "prime": false },
  { "number": 2, "prime": true }
];

function describe({ number, prime }) {
  return `${number} is ${prime ? "prime" : "not prime"}`;
}

function review(reply) {
  exact(reply, ["number", "prime"], "Use only the number and a prime flag.");
  assert.equal(typeof reply.prime, "boolean");
  const example = examples.find(row => row.number === reply.number);
  assert.ok(example, "No example for this number.");

  // Agreement is evidence only. A saved reply cannot change the examples.
  return {
    status: reply.prime === example.prime ? "Matches examples" : "Conflict with examples",
    savedReply: describe(reply),
    example: describe(example),
    accepted: false,
  };
}

const results = savedReplies.map(review);
assert.deepEqual(results, [
  { "status": "Conflict with examples", "savedReply": "1 is prime", "example": "1 is not prime", "accepted": false },
  { "status": "Matches examples", "savedReply": "1 is not prime", "example": "1 is not prime", "accepted": false },
  { "status": "Matches examples", "savedReply": "2 is prime", "example": "2 is prime", "accepted": false }
]);
console.log(JSON.stringify(results, null, 2));
