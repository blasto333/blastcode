// One synthetic loan. Offline usage: node ai/job_104.mjs [yes|no|skip]
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { exact, requireThat } from "./context.mjs";

const sample = {
  "loan": { "originalDueDay": "Tuesday", "renewed": true },
  "question": "Should this renewed library loan keep its original due day?"
};

// Even an explicit no leaves the new due day unspecified.
const drafts = {
  "yes":  { "keepOriginalDueDay": "yes" },
  "no":   { "keepOriginalDueDay": "no" },
  "skip": { "keepOriginalDueDay": "undecided" }
};

// A saved suggestion can identify the topic only.
const useful = { "topic": "renewal-due-day" };
const mistaken = [
  { "topic": "renewal-due-day", "answer": "yes" },
  { "topic": "renewal-due-day", "answer": "no" },
  { "topic": "renewal-due-day", "extensionDays": 7 },
  { "topic": "renewal-fee" }
];

export function reviewRenewal(choice = "skip", reply = useful) {
  exact(reply, ["topic"]);
  requireThat(reply.topic === "renewal-due-day", "Check the saved loan topic.");
  requireThat(typeof choice === "string" && Object.hasOwn(drafts, choice), "Choose yes, no or skip.");
  return {
    loan: { ...sample.loan },
    question: sample.question,
    options: Object.keys(drafts),
    draft: { ...drafts[choice] },
  };
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const skipped = reviewRenewal("skip", useful);
  assert.deepEqual(skipped, {
    ...sample, options: ["yes", "no", "skip"], draft: { keepOriginalDueDay: "undecided" },
  });
  assert.deepEqual(reviewRenewal(), skipped);
  for (const choice of ["yes", "no"]) {
    assert.deepEqual(reviewRenewal(choice), { ...skipped, draft: { keepOriginalDueDay: choice } });
  }
  for (const reply of mistaken) {
    assert.throws(() => reviewRenewal("skip", reply), /Unexpected fields|Check the saved loan topic/);
  }
  const [choice, ...extra] = process.argv.slice(2);
  if (extra.length || (choice !== undefined && !Object.hasOwn(drafts, choice))) {
    console.error("Usage: node ai/job_104.mjs [yes|no|skip]");
    process.exitCode = 1;
  } else {
    console.log(JSON.stringify(reviewRenewal(choice), null, 2));
  }
}
