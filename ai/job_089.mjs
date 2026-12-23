// Offline example. Run node ai/job_089.mjs on Node 24.
// On Node 20 use node --harmony-json-parse-with-source ai/job_089.mjs.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { readJson } from "../spec/data.mjs";
import { checkWorkflow, validateWorkflow } from "../spec/workflows.mjs";
import { seats } from "./observations.mjs";

const spec = readJson(new URL("../spec/class-flow.blastospec", import.meta.url));
const cases = validateWorkflow(spec);
const { version, operation, revision, state, actions, output } = spec;
assert.deepEqual([version, operation, revision], [4, "room.check-in.v1", 1]);

// Handwritten class-page observations. Record the two labels independently.
const observation = (action, guests, actual) => ({ action, inputs: {}, state: { guests }, actual });
const morning = undo => ({
  id: "morning", initial: { guests: 0 }, actual: 5,
  steps: [
    observation("check-in", 1, 4), observation("check-in", 2, 3),
    undo, observation("reset", 0, 5),
  ],
});
const restart = {
  id: "restart", initial: { guests: 2 }, actual: 3,
  steps: [observation("reset", 0, 5), observation("check-in", 1, 4)],
};
const saved = [
  [morning(observation("undo", 1, 3)), restart],
  [restart, morning(observation("undo", 2, 4))],
];

function check(path, results) {
  const report = { version, operation, revision, state, actions, output, target: "class-page", results };
  writeFileSync(path, JSON.stringify(report), { flag: "wx", mode: 0o600 });
  const [status, checked] = checkWorkflow(spec, cases, ["class-page", path]);
  assert.equal(status, 4);
  assert.equal(checked.mismatches.length, 1);
  const [difference] = checked.mismatches;
  assert.deepEqual([difference.id, difference.step, difference.action], ["morning", 3, "undo"]);
  return difference;
}

function display({ state, output }) {
  const { guests } = state;
  return guests + (guests === 1 ? " guest, " : " guests, ") + seats(output);
}

function explain({ step, expected, actual }) {
  const fields = [
    { field: "guest count", shown: actual.state.guests, expected: expected.state.guests },
    { field: "seat display", shown: actual.output, expected: expected.output },
  ];
  const wrong = fields.filter(value => value.shown !== value.expected);
  assert.equal(wrong.length, 1);
  const claim = { step, ...wrong[0] };
  const correct = fields.find(value => value.shown === value.expected);
  const text = display(actual) + ". The " + correct.field + " matches. The " + claim.field +
    " is wrong (" + claim.shown + " instead of " + claim.expected + ").";
  return { claim, text };
}

// Saved replies about the morning session. A vague mismatch, wrong number
// or claim that Reset fixed everything cannot identify the Undo error.
const replies = [
  { step: 3, field: "seat display", shown: 3, expected: 4 },
  { step: 3, field: "guest count", shown: 2, expected: 1 },
  { step: 3, field: "seat display", shown: 3, expected: 5 },
  { step: 3, field: "guest count", shown: 1, expected: 2 },
  { step: 4, field: "guest count", shown: 2, expected: 1 },
  { step: 3 },
  null,
];

function describeReply(reply) {
  if (reply === null) return "All steps match";
  const step = "Step " + reply.step;
  if (!reply.field) return step + " differs";
  return step + " · " + reply.field + " shows " + reply.shown + " instead of " + reply.expected;
}

const scratch = fileURLToPath(new URL("../.scratch/", import.meta.url));
mkdirSync(scratch, { recursive: true });
const dir = mkdtempSync(join(scratch, "job-089-"));
try {
  const reports = saved.map((results, i) => check(join(dir, i + ".json"), results));
  const explanations = reports.map(explain);
  const useful = replies.map(reply => explanations.map(({ claim }) => isDeepStrictEqual(reply, claim)));
  assert.deepEqual(useful, [
    [true, false], [false, true], [false, false], [false, false],
    [false, false], [false, false], [false, false],
  ]);

  const [, before, , reset] = cases.get("morning").steps;
  const matched = step => display({ state: step.state, output: step.expected });
  console.log("Synthetic class-page reports · " + operation + " · revision " + revision);
  console.log("morning step 2 · After two check-ins, both show " + matched(before) + ".");
  console.log("morning step 3 · Undo. Expected " + display(reports[0].expected) + ".");
  console.log("First report · " + explanations[0].text);
  console.log("Second report · " + explanations[1].text);
  console.log("morning step 4 · Reset. Both show " + matched(reset) + ". Only Undo failed.");
  console.log("\nSaved replies · First report / Second report");
  for (const [i, reply] of replies.entries()) {
    const verdicts = useful[i].map(ok => ok ? "useful" : "mistaken");
    console.log(describeReply(reply) + " · " + verdicts.join(" / "));
  }
} finally {
  rmSync(dir, { recursive: true, force: true });
}
