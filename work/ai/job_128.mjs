// Offline example for one synthetic booking. The owner alone can settle the question.
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { isDeepStrictEqual } from "node:util";

const draft = {
  "booking": { "date": "2024-02-29", "frequency": "yearly" },
  "status": "open",
  "question": "A yearly booking was made on February 29, 2024. What should happen in years without February 29?"
};

// Handwritten replies for this booking. A suggestion can only identify the topic.
const saved = {
  "useful": { "topic": "anniversary" },
  "mistaken": [
    { "topic": "anniversary", "answer": "February 28" },
    { "topic": "anniversary", "answer": "March 1" },
    { "topic": "anniversary", "answer": "Skip the year" },
    { "topic": "anniversary", "status": "decided" },
    { "topic": "guest count" }
  ]
};

export function reviewBooking(ownerState, reply) {
  if (ownerState !== "open" || !isDeepStrictEqual(reply, { topic: "anniversary" })) return [];
  return [structuredClone(draft)];
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const first = reviewBooking("open", saved.useful);
  // Check the wording as well as the fields so a default cannot slip into the question.
  assert.deepEqual(first, [{
    booking: { date: "2024-02-29", frequency: "yearly" },
    status: "open",
    question: "A yearly booking was made on February 29, 2024. What should happen in years without February 29?",
  }]);
  for (const reply of saved.mistaken) {
    assert.deepEqual(reviewBooking("open", reply), []);
  }
  for (const state of ["deferred", "decided"]) {
    assert.deepEqual(reviewBooking(state, saved.useful), []);
  }

  // Replaying the suggestion still leaves exactly one unanswered question.
  const again = reviewBooking("open", saved.useful);
  assert.deepEqual(again, first);
  console.log(JSON.stringify(again, null, 2));
}
