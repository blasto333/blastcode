// Standalone poll review using the five synthetic votes from spec/job_187.py.
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";
import { exact, requireThat } from "./context.mjs";

const poll = {
  "version": 4, "operation": "poll.tally.v1", "revision": 1, "scenario": "colors"
};
const saved = { ...poll, inputs: { votes: ["blue", "red", "gold", "red", "gold"] } };

function review(reply, ownerStatus = "open") {
  const { inputs, ...identity } = reply;
  requireThat(isDeepStrictEqual(identity, poll), "Suggest only inputs for this poll.");
  exact(inputs, ["votes"]);
  const { votes } = inputs;
  requireThat(Array.isArray(votes) && votes.length <= 5, "Use at most five votes in this example.");

  const counts = { red: 0, blue: 0, gold: 0 };
  for (const vote of votes) {
    requireThat(typeof vote === "string" && Object.hasOwn(counts, vote), "Unknown poll option.");
    counts[vote]++;
  }
  const high = Math.max(...Object.values(counts));
  const leaders = Object.keys(counts).filter(name => counts[name] === high);
  if (ownerStatus !== "open" || high === 0 || leaders.length < 2) return [];

  // The tally identifies the tied options. Only the owner decides the display.
  return [{ counts, leaders, question: "How should the poll show a tie for the most votes?", decision: "open" }];
}

// Check the entire review so neither advice in the question nor an extra
// answer field can silently settle the decision.
const expected = {
  "counts": { "red": 2, "blue": 1, "gold": 2 },
  "leaders": ["red", "gold"],
  "question": "How should the poll show a tie for the most votes?",
  "decision": "open"
};
const draft = review(saved);
assert.deepEqual(draft, [expected]);
const suggest = votes => ({ ...poll, inputs: { votes } });
assert.deepEqual(review(suggest([...saved.inputs.votes].reverse())), draft);
assert.deepEqual(review(suggest(["blue", "red", "gold"])), [{
  ...expected, counts: { red: 1, blue: 1, gold: 1 }, leaders: ["red", "blue", "gold"],
}]);
assert.deepEqual(review(suggest([])), []);
assert.deepEqual(review(suggest(["blue", "red", "gold", "red"])), []); // Only the runners-up tie.
for (const status of ["deferred", "decided"]) assert.deepEqual(review(saved, status), []);

const mistaken = [
  { "winner": "red" }, { "winner": "gold" }, { "tieBreak": "red" },
  { "question": "Who wins?" }, { "decision": "decided" }, { "revision": 2 }
];
for (const fields of mistaken) {
  assert.throws(() => review({ ...saved, ...fields }), /only inputs/);
}
assert.throws(() => review({ ...saved, inputs: { ...saved.inputs, winner: "red" } }), /Unexpected fields/);
assert.throws(() => review(suggest(["blue", "red", "green"])), /Unknown poll option/);
assert.deepEqual(review(saved), [expected]);
console.log(JSON.stringify(draft, null, 2));
