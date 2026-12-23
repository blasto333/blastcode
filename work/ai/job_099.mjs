// Offline Vibe example for docs/showcases/steakhouse.md. These are synthetic
// menu revisions, independent of the service inventories in vibe.mjs.
import { isDeepStrictEqual as same } from "node:util";

const change = {
  "app": "Alder & Ember",
  "from": "menu-17",
  "to": "menu-18",
  "request": "Change tomorrow’s side from charred asparagus ($16) to wild mushrooms ($18). Leave tonight’s menu alone.",
  "decision": "Draft only. The owner decides whether to accept the edit."
};

// Check this independently written owner summary against the previews below.
const owner = [
  {
    "revision": "menu-17",
    "passed": ["Website", "iPhone", "Android"],
    "failed": [],
    "untested": []
  },
  {
    "revision": "menu-18",
    "passed": ["Website"],
    "failed": [
      { "screen": "iPhone", "day": "tomorrow", "expected": "Wild mushrooms ($18)", "shown": "Charred asparagus ($16)" }
    ],
    "untested": ["Android"]
  }
];

// Each preview covers both days. A null entry means no run for this screen
// at this revision. An older preview cannot supply either result.
const developer = [
  {
    "revision": "menu-17",
    "expected": { "tonight": "Charred asparagus ($16)", "tomorrow": "Charred asparagus ($16)" },
    "previews": {
      "Website": { "tonight": "Charred asparagus ($16)", "tomorrow": "Charred asparagus ($16)" },
      "iPhone":  { "tonight": "Charred asparagus ($16)", "tomorrow": "Charred asparagus ($16)" },
      "Android": { "tonight": "Charred asparagus ($16)", "tomorrow": "Charred asparagus ($16)" }
    }
  },
  {
    "revision": "menu-18",
    "expected": { "tonight": "Charred asparagus ($16)", "tomorrow": "Wild mushrooms ($18)" },
    "previews": {
      "Website": { "tonight": "Charred asparagus ($16)", "tomorrow": "Wild mushrooms ($18)" },
      "iPhone":  { "tonight": "Charred asparagus ($16)", "tomorrow": "Charred asparagus ($16)" },
      "Android": null
    }
  }
];

// Handwritten answers to "Which revision, which checks failed, and which
// screens still need testing?" A reply never selects the current revision.
const savedReplies = [
  { "revision": "menu-18", "failed": ["iPhone tomorrow"], "untested": ["Android"] },
  { "revision": "menu-17", "failed": ["iPhone tomorrow"], "untested": ["Android"] },
  { "revision": "menu-18", "failed": [], "untested": ["Android"] },
  { "revision": "menu-18", "failed": ["iPhone tomorrow"], "untested": [] },
  { "revision": "menu-18", "failed": ["iPhone tomorrow", "Android tomorrow"], "untested": [] }
];

function summarize({ revision, expected, previews }) {
  const result = { revision, passed: [], failed: [], untested: [] };
  for (const screen of ["Website", "iPhone", "Android"]) {
    const preview = previews[screen];
    if (preview === null) {
      result.untested.push(screen);
      continue;
    }
    const failures = ["tonight", "tomorrow"].filter(day => preview[day] !== expected[day]);
    if (!failures.length) result.passed.push(screen);
    for (const day of failures) {
      result.failed.push({ screen, day, expected: expected[day], shown: preview[day] });
    }
  }
  return result;
}

const results = developer.map(summarize);
if (!same(results.map(row => row.revision), [change.from, change.to]) || !same(owner, results)) {
  throw new Error("Check the menu revisions and both views before showing this draft.");
}

const findings = results.map(({ revision, failed, untested }) => ({
  revision,
  failed: failed.map(({ screen, day }) => `${screen} ${day}`),
  untested,
}));
const answer = findings[1];
const replyReview = savedReplies.map((reply, index) => ({
  reply: index + 1,
  verdict: same(reply, answer) ? "useful" : "mistaken",
  differences: Object.keys(answer).filter(key => !same(reply[key], answer[key])),
}));

console.log(JSON.stringify({
  mode: "Blasto Vibe · synthetic menu review",
  change,
  owner,
  developer: developer.map((report, index) => ({ ...report, ...findings[index] })),
  next: `Recheck tomorrow’s side on iPhone and preview both days on Android for ${change.to}.`,
  replyReview,
}, null, 2));
