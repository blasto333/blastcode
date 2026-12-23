// Offline password requirements review. Only synthetic field states are needed.
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { exact, requireThat } from "./context.mjs";

const rule = {
  "field": "maximumLength",
  "question": "The requirements specify only a minimum. What maximum password length, if any, should the app allow?"
};

// A saved reply can suggest a field. Only the owner can supply a limit,
// explicitly choose no limit, or put the question off.
export function reviewPassword(owner, saved) {
  exact(saved, ["exercise", "revision", "reply"]);
  requireThat(saved.exercise === "password" && saved.revision === 1, "Check the password exercise and revision.");
  exact(saved.reply, ["field"]);
  const { field } = saved.reply;
  requireThat(["minimumLength", "maximumLength", "none"].includes(field), "Unknown password review field.");

  const open = !Object.hasOwn(owner ?? {}, rule.field);
  exact(owner, open ? ["minimumLength"] : ["minimumLength", "maximumLength"]);
  requireThat(owner.minimumLength === "specified" &&
    (open || ["specified", "no-limit", "deferred"].includes(owner.maximumLength)),
    "Check the owner's password requirement states.");
  return open && field === rule.field ? [rule.question] : [];
}

const replies = {
  "maximum": { "exercise": "password", "revision": 1, "reply": { "field": "maximumLength" } },
  "minimum": { "exercise": "password", "revision": 1, "reply": { "field": "minimumLength" } },
  "neither": { "exercise": "password", "revision": 1, "reply": { "field": "none" } }
};

// Each row is an independent owner snapshot. A mistaken suggestion about
// the known minimum misses the gap and leaves it open for the next review.
const examples = [
  { "owner": { "minimumLength": "specified" }, "askOn": ["maximum"] },
  { "owner": { "minimumLength": "specified", "maximumLength": "deferred" }, "askOn": [] },
  { "owner": { "minimumLength": "specified", "maximumLength": "specified" }, "askOn": [] },
  { "owner": { "minimumLength": "specified", "maximumLength": "no-limit" }, "askOn": [] }
];

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const expected = "The requirements specify only a minimum. What maximum password length, if any, should the app allow?";
  for (const { owner, askOn } of examples) {
    Object.freeze(owner);
    for (const [name, saved] of Object.entries(replies)) {
      const questions = reviewPassword(owner, saved);
      assert.deepEqual(questions, askOn.includes(name) ? [expected] : []);
    }
    const saved = replies.maximum;
    for (const extra of [{ answer: "no-limit" }, { question: "Use this limit" }, { approved: true }]) {
      assert.throws(() => reviewPassword(owner, { ...saved, reply: { ...saved.reply, ...extra } }), /Unexpected fields/);
    }
    assert.throws(() => reviewPassword(owner, { ...saved, revision: 2 }), /revision/);
  }
  const { owner } = examples[0];
  console.log(JSON.stringify({
    owner, decisionBy: "owner",
    useful: reviewPassword(owner, replies.maximum),
    mistaken: reviewPassword(owner, replies.minimum)
  }, null, 2));
}
