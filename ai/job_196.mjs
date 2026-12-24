// Offline example: node ai/job_196.mjs [skip|reject|swap]
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { exact, requireThat } from "./context.mjs";

const examples = [
  { id: "below", inputs: { value: -8, low: 0, high: 10 }, expected: 0 },
  { id: "inside", inputs: { value: 2, low: 0, high: 10 }, expected: 2 },
  { id: "above", inputs: { value: 12, low: 0, high: 10 }, expected: 10 },
  { id: "equal", inputs: { value: 6, low: 0, high: 0 }, expected: 0 },
];

// Blasto stops on reversed bounds. How the app handles them is an owner choice.
const savedReply = { scenario: "reversed", inputs: { value: 2, low: 10, high: 0 } };

export function draftClampReview(ownerAnswer = "skip", reply = savedReply) {
  exact(reply, ["scenario", "inputs"]);
  exact(reply.inputs, ["value", "low", "high"]);
  const { value, low, high } = reply.inputs;
  requireThat(reply.scenario === "reversed" && [value, low, high].every(Number.isSafeInteger) && low > high,
    "Suggest a whole number with the lower bound greater than the upper bound.");
  requireThat(["skip", "reject", "swap"].includes(ownerAnswer), "Choose skip, reject or swap.");

  return {
    question: `What should the app do when clamping ${value} with reversed bounds (lower bound ${low}, upper bound ${high})?`,
    inputs: { value, low, high },
    decision: ownerAnswer === "skip" ? "undecided" : ownerAnswer,
    examples: structuredClone(examples),
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const before = structuredClone(examples);
  const skipped = draftClampReview("skip");
  assert.deepEqual(skipped, {
    question: "What should the app do when clamping 2 with reversed bounds (lower bound 10, upper bound 0)?",
    inputs: { value: 2, low: 10, high: 0 },
    decision: "undecided",
    examples: before,
  });
  assert.deepEqual(draftClampReview(), skipped);
  for (const choice of ["reject", "swap"]) {
    assert.deepEqual(draftClampReview(choice), { ...skipped, decision: choice });
    assert.throws(() => draftClampReview("skip", { ...savedReply, answer: choice }), /Unexpected fields/);
  }
  for (const { inputs } of examples) {
    assert.throws(() => draftClampReview("skip", { ...savedReply, inputs }), /lower bound/);
  }
  // Each review gets its own copy, including the inputs nested in each example.
  const reopened = draftClampReview("skip");
  assert.deepEqual(reopened, skipped);
  for (const [index, row] of reopened.examples.entries()) {
    assert.notEqual(row.inputs, skipped.examples[index].inputs);
  }
  assert.deepEqual(examples, before);

  try {
    requireThat(process.argv.length <= 3, "Supply at most one owner answer.");
    console.log(JSON.stringify(draftClampReview(process.argv[2]), null, 2));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
