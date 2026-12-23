// One bus, three ticket holders and one guide who joins at Market, halfway
// from Station to Museum. Only the operator can confirm each segment's count.
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { exact, requireThat } from "./context.mjs";
import { reviewTour } from "./tour.mjs";

const questions = {
  "before": "Does the guide ride the bus from Station to Market?",
  "after": "Does the guide ride the bus from Market to Museum?"
};
const segments = Object.keys(questions);

// Handwritten single-guide suggestions, each bound to its own segment.
const saved = {
  "before": { "segment": "before", "exercise": "tour", "revision": 1, "reply": { "field": "guides" } },
  "after": { "segment": "after", "exercise": "tour", "revision": 1, "reply": { "field": "guides" } }
};
const mistaken = {
  "segment": "after", "exercise": "tour", "revision": 1, "reply": { "field": "paidTickets" }
};

const states = new Map([
  ["open", "open"], ["deferred", "deferred"], [0, "onsite"], [1, "decided"]
]);

export function reviewRoute(owner, replies = saved) {
  exact(owner, segments);
  exact(replies, segments);
  const review = {};
  for (const key of segments) {
    const guides = owner[key];
    requireThat(states.has(guides), "Use open, deferred, 0 or 1 for each segment.");
    exact(replies[key], ["segment", "exercise", "revision", "reply"]);
    const { segment, ...suggestion } = replies[key];
    requireThat(segment === key, "Check the segment of each saved suggestion.");
    const ask = reviewTour(states.get(guides), suggestion).length > 0;
    review[key] = { guides, question: ask ? questions[key] : null };
  }
  return review;
}

// Each segment has its own draft. The first four snapshots show the halfway
// pickup. The rest check reversed counts, a pause and a missed question.
const examples = [
  { "before": "open", "after": "open", "ask": ["before", "after"] },
  { "before": "open", "after": 1, "ask": ["before"] },
  { "before": 0, "after": "open", "ask": ["after"] },
  { "before": 0, "after": 1, "ask": [] },
  { "before": 1, "after": "open", "ask": ["after"] },
  { "before": "open", "after": 0, "ask": ["before"] },
  { "before": "deferred", "after": "open", "ask": ["after"] },
  { "before": 0, "after": "open", "tickets": true, "ask": [] }
];

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  // Even a plausible zero in a saved reply cannot stand in for the operator.
  const supplied = { ...saved.before, reply: { field: "guides", answer: 0 } };
  assert.throws(() => reviewRoute({ before: "open", after: 1 }, { ...saved, before: supplied }), /Unexpected fields/);
  for (const { before, after, tickets, ask } of examples) {
    const replies = tickets ? { ...saved, after: mistaken } : saved;
    const review = reviewRoute({ before, after }, replies);
    assert.deepEqual([review.before.guides, review.after.guides], [before, after]);
    assert.deepEqual(segments.filter(key => review[key].question), ask);
    console.log(JSON.stringify({ suggestedAfter: replies.after.reply.field, ...review }));
  }
}
