// Offline class review. Run with Node 24 from the repository root.
// Only the saved suggestion goes through AI review. All screens are synthetic.
import assert from "node:assert/strict";
import { read, validateContext } from "./context.mjs";
import { review } from "./questions.mjs";

const sample = name => read(new URL(name, import.meta.url));
const context = sample("room-context.json");
validateContext(context);
const local = sample("room-review.json");
const reply = sample("room-reply.json");
const drafts = review(context, local, [reply]);

// Respect coverage and deferral. Never turn a suggestion into a screen or rule.
if (drafts.length === 0) {
  console.log("No class question to review.");
} else {
  const [draft] = drafts;
  assert.equal(draft.operation, "room.seats.v1");
  assert.equal(draft.revision, 1);
  assert.equal(draft.scenario, "full");
  assert.equal(draft.inputs.guests, 5);

  // The count-only row omits both display observations. Other variants change one value.
  const screens = [
    {"case":"demo",           "seatsLeft":0, "message":"Class full", "checkIn":"disabled"},
    {"case":"count only",     "seatsLeft":0},
    {"case":"other message",  "seatsLeft":0, "message":"1 seat left", "checkIn":"disabled"},
    {"case":"other button",   "seatsLeft":0, "message":"Class full", "checkIn":"enabled"},
    {"case":"wrong count",    "seatsLeft":1, "message":"Class full", "checkIn":"disabled"}
  ];

  // Compare display evidence with the current demo, never with inferred intent.
  function compare(observed, demo) {
    if (observed === undefined) return "unobserved";
    return observed === demo ? "same" : "different";
  }

  const rows = screens.map(screen => ({
    case: screen.case,
    countMatches: screen.seatsLeft === 5 - draft.inputs.guests,
    messageVsDemo: compare(screen.message, "Class full"),
    checkInVsDemo: compare(screen.checkIn, "disabled"),
  }));
  assert.deepEqual(rows.map(r => [r.countMatches, r.messageVsDemo, r.checkInVsDemo]), [
    [true, "same", "same"],
    [true, "unobserved", "unobserved"],
    [true, "different", "same"],
    [true, "same", "different"],
    [false, "same", "same"],
  ]);

  console.log("Five arrivals leave zero seats under the sample rule. This case is outside the saved Spec examples.");
  console.log("The demo shows “Class full” and disables check-in.");
  console.table(rows);
  console.log("Open for the teacher — What message should visitors see at five arrivals?");
  console.log("Open for the teacher — What should happen to the check-in button?");
}
