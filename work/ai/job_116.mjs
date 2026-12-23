// Offline thermometer example. The owner tracks coverage by region, so a
// decision at absolute zero says nothing about readings strictly below it.
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { exact, requireThat } from "./context.mjs";

const local = { "covered": ["at", "above"], "deferred": [] };

// Handwritten suggestions for the same thermometer. Only the reading can vary.
const saved = {
  "below": { "exercise": "temperature", "revision": 1, "reply": { "kelvin": -0.01 } },
  "at":    { "exercise": "temperature", "revision": 1, "reply": { "kelvin": 0 } },
  "above": { "exercise": "temperature", "revision": 1, "reply": { "kelvin": 0.01 } }
};

export function reviewTemperature(owner, suggestion) {
  exact(owner, ["covered", "deferred"]);
  const { covered, deferred } = owner;
  requireThat([covered, deferred].every(list => Array.isArray(list) &&
    list.every(region => ["below", "at", "above"].includes(region))), "Check temperature coverage.");

  exact(suggestion, ["exercise", "revision", "reply"]);
  const { exercise, revision, reply } = suggestion;
  requireThat(exercise === "temperature" && revision === 1, "Check the temperature exercise and revision.");
  exact(reply, ["kelvin"]);
  requireThat(Number.isFinite(reply.kelvin), "Use a finite reading in kelvin.");

  // The Kelvin scale identifies the gap. It supplies no rule for the app.
  if (reply.kelvin >= 0 || covered.includes("below") || deferred.includes("below")) return [];
  return ["How should the app handle temperature readings below absolute zero?"];
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const questions = reviewTemperature(local, saved.below);
  // Pin the entire output so an added cutoff, suggested action or answer fails.
  assert.deepEqual(questions, ["How should the app handle temperature readings below absolute zero?"]);
  for (const mistaken of [saved.at, saved.above]) {
    assert.deepEqual(reviewTemperature(local, mistaken), []);
  }
  const covered = { ...local, covered: [...local.covered, "below"] };
  const deferred = { ...local, deferred: ["below"] };
  assert.deepEqual(reviewTemperature(covered, saved.below), []);
  assert.deepEqual(reviewTemperature(deferred, saved.below), []);

  const injected = { ...saved.below.reply, cutoff: 0 };
  assert.throws(() => reviewTemperature(local, { ...saved.below, reply: injected }), /Unexpected fields/);
  assert.throws(() => reviewTemperature(deferred, { ...saved.below, answer: "reject" }), /Unexpected fields/);
  assert.throws(() => reviewTemperature(local, { ...saved.below, revision: 2 }), /revision/);
  console.log(questions[0]);
}
