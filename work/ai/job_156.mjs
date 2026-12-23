// Offline Roman numeral review with two synthetic owner choices.
import assert from "node:assert/strict";
import { exact, requireThat } from "./context.mjs";

const ownerExamples = Object.freeze({ "IV": 4, "VI": 6 });

// Handwritten replies stay local. The shared proposal format excludes answers.
const savedReply = { "numeral": "IIII", "acceptAs": 4 };
const useful = { "numeral": "IV", "acceptAs": 4 };
const mistaken = { "numeral": "IV", "acceptAs": 6 };

function review(reply) {
  exact(reply, ["numeral", "acceptAs"]);
  const { numeral, acceptAs } = reply;
  requireThat(["IV", "VI", "IIII"].includes(numeral) && Number.isSafeInteger(acceptAs) && acceptAs > 0,
    "Use a sample numeral and a positive whole number.");

  // Look up the exact spelling. Agreement on the value of IV cannot settle IIII.
  const ownerValue = Object.hasOwn(ownerExamples, numeral) ? ownerExamples[numeral] : null;
  return {
    suggestion: { numeral, acceptAs },
    ownerValue,
    status: ownerValue === null ? "needs-owner-review"
      : ownerValue === acceptAs ? "matches-owner-example" : "conflicts-with-owner-example",
    question: ownerValue === null ? "Should the reader accept IIII as well as IV for four?" : null,
  };
}

// The local review is readable as data, independently of the comparison above.
const pending = {
  "suggestion": { "numeral": "IIII", "acceptAs": 4 },
  "ownerValue": null,
  "status": "needs-owner-review",
  "question": "Should the reader accept IIII as well as IV for four?"
};
assert.deepEqual(review(savedReply), pending);
assert.equal(review(useful).status, "matches-owner-example");
assert.equal(review(mistaken).status, "conflicts-with-owner-example");
assert.throws(() => review({ ...savedReply, approved: true }), /Unexpected fields/);
assert.deepEqual(review(savedReply), pending);
assert.deepEqual(ownerExamples, { IV: 4, VI: 6 });

console.log(JSON.stringify({ ownerExamples, ...pending }, null, 2));
