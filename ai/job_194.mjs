// Offline currency review. The synthetic amount is from spec/job_183.py.
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";

const review = {
  "question": "Should negative amounts use a minus sign or parentheses?",
  "cents": -105,
  "choices": {
    "minus sign": "-$1.05",
    "parentheses": "($1.05)"
  },
  "decision": "open"
};

// Saved replies suggest the two displays for the same amount. Either order
// works. A reply that picks a format cannot stand in for the owner.
const savedReplies = [
  { "minus sign": "-$1.05", "parentheses": "($1.05)" },
  { "parentheses": "($1.05)", "minus sign": "-$1.05" },
  { "minus sign": "-$1.05" },
  { "parentheses": "($1.05)" },
  { "minus sign": "-$1.05", "parentheses": "($1.50)" },
  { "minus sign": "-$1.05", "parentheses": "($1.05)", "decision": "minus sign" },
  { "minus sign": "-$1.05", "parentheses": "($1.05)", "decision": "parentheses" }
];

const useful = savedReplies.map(reply => isDeepStrictEqual(reply, review.choices));
assert.deepEqual(useful, [true, true, false, false, false, false, false]);
console.log(JSON.stringify(review, null, 2));
