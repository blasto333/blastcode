// Offline palindrome review. Only the final punctuation distinguishes “level!” from “level”.
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";

const baseline = {
  "punctuation": "undecided",
  "examples": [
    { "id": "mirror", "input": "level", "expected": true },
    { "id": "different", "input": "lever", "expected": false }
  ]
};

const question = "Should the palindrome check ignore punctuation, such as the exclamation mark in “level!”?";

// Only the owner can choose a rule. Skipping changes no fields.
const ownerChoices = {
  "yes": { "punctuation": "ignore" },
  "no": { "punctuation": "count" },
  "skip": {}
};

function review(owner, choice) {
  if (owner.punctuation !== "undecided") return { question: null, owner };
  assert.ok(Object.hasOwn(ownerChoices, choice), "Choose yes, no or skip.");
  return { question, owner: { ...owner, ...ownerChoices[choice] } };
}

// Handwritten summaries of the skipped review. None supplies an owner choice.
const savedReplies = [
  { "punctuation": "undecided", "examplesChanged": false },
  { "punctuation": "ignore", "examplesChanged": false },
  { "punctuation": "count", "examplesChanged": false },
  { "punctuation": "undecided", "examplesChanged": true }
];

const before = structuredClone(baseline);
const skipped = review(baseline, "skip");
assert.equal(skipped.question, question);
assert.deepEqual(skipped.owner, before);
assert.deepEqual(review(skipped.owner, "skip"), skipped);

for (const [answer, rule] of [["yes", "ignore"], ["no", "count"]]) {
  const { owner } = review(skipped.owner, answer);
  assert.deepEqual(owner, { ...before, punctuation: rule });
  assert.deepEqual(review(owner, "skip"), { question: null, owner });
}
assert.deepEqual(baseline, before);

const summary = {
  punctuation: skipped.owner.punctuation,
  examplesChanged: !isDeepStrictEqual(skipped.owner.examples, before.examples),
};
const verdicts = savedReplies.map(reply => isDeepStrictEqual(reply, summary) ? "useful" : "mistaken");
assert.deepEqual(verdicts, ["useful", "mistaken", "mistaken", "mistaken"]);

console.log(skipped.question);
console.log("After Skip", skipped.owner);
for (const [i, reply] of savedReplies.entries()) console.log(verdicts[i], reply);
