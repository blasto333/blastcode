// Offline Luhn review. These synthetic inputs have no expected validation result.
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";

// A saved reply can point to the topic. Only the owner can settle it.
function reviewLuhn(status, reply) {
  if (status !== "open" || !isDeepStrictEqual(reply, { field: "separators" })) return [];
  return [{
    "status": "open",
    "inputs": ["12 30", "12-30"],
    "question": "Should the Luhn check ignore spaces or dashes in the input?"
  }];
}

// Handwritten replies for this exercise. An answer for even one separator
// would make a decision the owner hasn't made.
const saved = {
  "useful": { "field": "separators" },
  "mistaken": [
    { "field": "separators", "ignoreSpaces": true },
    { "field": "separators", "ignoreDashes": true },
    { "field": "separators", "answer": "both" },
    { "field": "separators", "answer": "neither" },
    { "field": "separators", "status": "decided" }
  ]
};

const draft = reviewLuhn("open", saved.useful);
assert.deepEqual(draft, [{
  status: "open",
  inputs: ["12 30", "12-30"],
  question: "Should the Luhn check ignore spaces or dashes in the input?"
}]);
for (const reply of saved.mistaken) assert.deepEqual(reviewLuhn("open", reply), []);
for (const status of ["deferred", "decided"]) assert.deepEqual(reviewLuhn(status, saved.useful), []);
assert.deepEqual(reviewLuhn("open", saved.useful), draft);
console.log(JSON.stringify(draft, null, 2));
