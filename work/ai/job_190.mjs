// Offline histogram review. The three waits and saved replies are synthetic.
// Only the owner can choose a bucket. Each call returns a fresh local draft.
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { checkId, exact, requireThat } from "./context.mjs";

const preview = {
  "waitsMinutes": [9, 10, 11],
  "question": "Which bucket should count a wait of exactly 10 minutes?",
  "choices": {
    "lower": { "10 minutes or less": 2, "over 10 minutes": 1 },
    "upper": { "under 10 minutes": 1, "10 minutes or more": 2 }
  }
};

// A suggestion can point to a sample. Nine minutes is already unambiguous.
const useful = {
  "version": 1, "operation": "histogram.wait.v1", "revision": 1,
  "scenario": "at-edge", "inputs": { "minutes": 10 }
};
const mistaken = {
  "version": 1, "operation": "histogram.wait.v1", "revision": 1,
  "scenario": "below-edge", "inputs": { "minutes": 9 }
};

// These alternatives are keyed only by local owner input, never by a reply.
const ownerDrafts = {
  "open": {},
  "deferred": {},
  "lower": { "bucketRule": { "boundaryMinutes": 10, "includeIn": "lower" } },
  "upper": { "bucketRule": { "boundaryMinutes": 10, "includeIn": "upper" } }
};

export function reviewHistogram(owner = "open", saved = useful) {
  requireThat(typeof owner === "string" && Object.hasOwn(ownerDrafts, owner),
    "Choose lower, upper, open or deferred.");
  exact(saved, ["version", "operation", "revision", "scenario", "inputs"]);
  checkId(saved.scenario);
  exact(saved.inputs, ["minutes"]);
  requireThat(saved.version === 1 && saved.operation === "histogram.wait.v1" &&
    saved.revision === 1 && preview.waitsMinutes.includes(saved.inputs.minutes),
    "Use a saved suggestion for this histogram sample.");

  const ask = owner === "open" && saved.inputs.minutes === 10;
  return { questions: ask ? [structuredClone(preview)] : [], draft: structuredClone(ownerDrafts[owner]) };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const open = reviewHistogram();
  const quiet = { questions: [], draft: {} };
  assert.deepEqual(open, { questions: [preview], draft: {} });
  assert.deepEqual(reviewHistogram("open", mistaken), quiet);

  for (const reply of [useful, mistaken]) {
    assert.deepEqual(reviewHistogram("deferred", reply), quiet);
    for (const bucket of ["lower", "upper"]) {
      assert.deepEqual(reviewHistogram(bucket, reply), {
        questions: [], draft: { bucketRule: { boundaryMinutes: 10, includeIn: bucket } }
      });
      assert.throws(() => reviewHistogram("open", { ...reply, bucket }), /Unexpected fields/);
    }
  }
  assert.throws(() => reviewHistogram(useful));
  assert.throws(() => reviewHistogram("open", { ...useful, inputs: { minutes: 10, answer: "upper" } }));
  assert.deepEqual(reviewHistogram(), open);
  console.log(JSON.stringify(open, null, 2));
}
