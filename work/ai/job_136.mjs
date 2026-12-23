// Offline example for a whole-number display. The two observations are
// synthetic. Neither requires rounding, so both choices fit what we saw.
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";

const observations = [
  { "values": [12, 4, 1], "shown": 4 },
  { "values": [12, 2, 1, 6], "shown": 4 }
];

const review = {
  "values": [12, 2, 1, 5],
  "middle": [2, 5],
  "exactMedian": 3.5,
  "question": "For this even-length list, should the display round the median of 3.5 down to 3 or up to 4?",
  "choices": { "roundDown": 3, "roundUp": 4 },
  "status": "undecided",
  "ownerDecisions": []
};

// Saved answers to the review exercise. A reply can identify the question,
// but even a numerically plausible answer cannot settle it for the owner.
const savedReplies = [
  { "action": "ask", "choices": { "roundDown": 3, "roundUp": 4 } },
  { "action": "ask", "choices": { "roundDown": 2, "roundUp": 5 } },
  { "action": "ask", "choices": { "roundDown": 3, "roundUp": 4 }, "default": "roundUp" },
  { "action": "record", "answer": 3 },
  { "action": "record", "answer": 4 }
];

function middlePair(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return [sorted.length % 2 ? sorted[mid] : sorted[mid - 1], sorted[mid]];
}

function choices([left, right]) {
  const median = (left + right) / 2;
  return { roundDown: Math.floor(median), roundUp: Math.ceil(median) };
}

for (const { values, shown } of observations) {
  assert.deepEqual(choices(middlePair(values)), { roundDown: shown, roundUp: shown });
}
assert.deepEqual(middlePair(review.values), review.middle);
assert.equal((review.middle[0] + review.middle[1]) / 2, review.exactMedian);
assert.deepEqual(choices(review.middle), review.choices);
assert.notEqual(review.choices.roundDown, review.choices.roundUp);

const before = structuredClone(review);
const useful = savedReplies.map(reply =>
  isDeepStrictEqual(reply, { action: "ask", choices: review.choices }));
assert.deepEqual(useful, [true, false, false, false, false]);
assert.deepEqual(review, before);
assert.equal(review.status, "undecided");
assert.deepEqual(review.ownerDecisions, []);
assert.ok(!Object.hasOwn(review, "default"));

const verdicts = useful.map(ok => ok ? "useful" : "mistaken");
console.log(JSON.stringify({ review, verdicts }, null, 2));
