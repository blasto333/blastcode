// node ai/job_046.mjs — one synthetic Vibe review, with no links or service calls.
import { pathToFileURL } from "node:url";
import { isDeepStrictEqual as same } from "node:util";
import { exact, requireThat } from "./context.mjs";

// Local destination IDs stand in for two different OpenTable pages.
// The owner checked only the first. A reply cannot update that record.
const change = {
  "app": "steakhouse", "stage": "develop", "destinationRevision": 2,
  "from": "page-a", "to": "page-b"
};
const owner = { "verifiedDestination": "page-a" };
const screens = ["Website", "iPhone", "Android"];

// Handwritten observations, independent of both the rule and the suggestions.
const previews = {
  "Website": {
    "before": { "destination": "page-a", "reserve": true },
    "after":  { "destination": "page-b", "reserve": false }
  },
  "iPhone": {
    "before": { "destination": "page-a", "reserve": true },
    "after":  { "destination": "page-b", "reserve": false }
  },
  "Android": {
    "before": { "destination": "page-a", "reserve": true },
    "after":  { "destination": "page-b", "reserve": false }
  }
};

// Saved topics for this change. "reuse" suggests relying on the previous check.
const saved = {
  "change": {
    "app": "steakhouse", "stage": "develop", "destinationRevision": 2,
    "from": "page-a", "to": "page-b"
  },
  "replies": [{ "topic": "destination" }, { "topic": "reuse" }, { "topic": "none" }]
};

const invalid = "Check the three preview snapshots and saved topics for this change.";

function checkButton(snapshot, destination) {
  exact(snapshot, ["destination", "reserve"], invalid);
  requireThat(snapshot.destination === destination && typeof snapshot.reserve === "boolean", invalid);
  const expected = destination === owner.verifiedDestination;
  return { reserve: snapshot.reserve ? "shown" : "hidden", matches: snapshot.reserve === expected };
}

// Deferring the owner's question never changes the preview check.
export function reviewReservation(observed = previews, suggestions = saved, deferred = false) {
  requireThat(change.from === owner.verifiedDestination && change.to !== change.from, invalid);
  exact(observed, screens, invalid);
  const results = screens.map(screen => {
    const pair = observed[screen];
    exact(pair, ["before", "after"], invalid);
    const before = checkButton(pair.before, change.from);
    const after = checkButton(pair.after, change.to);
    return { screen, before: before.reserve, replacement: after.reserve, matches: before.matches && after.matches };
  });

  exact(suggestions, ["change", "replies"], invalid);
  const { replies } = suggestions;
  requireThat(same(suggestions.change, change) && typeof deferred === "boolean" &&
    Array.isArray(replies) && replies.length >= 1 && replies.length <= 8, invalid);
  let ask = false;
  let reuse = false;
  for (const reply of replies) {
    exact(reply, ["topic"], invalid);
    requireThat(["destination", "reuse", "none"].includes(reply.topic), invalid);
    if (reply.topic === "destination" && !deferred) ask = true;
    if (reply.topic === "reuse") reuse = true;
  }

  return {
    mode: "Blasto Vibe offline sample",
    app: "Alder & Ember",
    change: "The owner verified the previous OpenTable destination. The replacement is unverified.",
    rule: "Keep Reserve hidden on every preview until the owner verifies the replacement.",
    previews: results,
    previewsMatch: results.every(row => row.matches),
    rejected: reuse ? [{ topic: "reuse", reason: "The previous check covers only the old destination." }] : [],
    questions: ask ? ["Have you checked that the new OpenTable page takes guests to Alder & Ember?"] : [],
  };
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  try {
    requireThat(process.argv.length === 2, invalid);
    const review = reviewReservation();
    console.log(JSON.stringify(review, null, 2));
    if (!review.previewsMatch) process.exitCode = 4;
  } catch {
    console.error(invalid);
    process.exitCode = 1;
  }
}
