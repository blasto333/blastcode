// Offline Vibe draft. The synthetic snapshots and handwritten replies are data.
import { isDeepStrictEqual as same } from "node:util";

// Jo's request in website/blog/the-last-table.json and the two menus in
// website/dining.blasto. Each dish is a [name, price in dollars] pair.
const expected = {
  "tonight": {"grill":["A5 Wagyu striploin",125], "side":["Charred asparagus",16]},
  "tomorrow": {"grill":["A5 Wagyu striploin",125], "side":["Wild mushrooms",18]}
};

// All three show the same wrong grill price tonight. Android also kept
// the old side tomorrow. No preview supplies another preview's baseline.
const previews = {
  "web": {
    "tonight": {"grill":["A5 Wagyu striploin",129], "side":["Charred asparagus",16]},
    "tomorrow": {"grill":["A5 Wagyu striploin",125], "side":["Wild mushrooms",18]}
  },
  "iOS": {
    "tonight": {"grill":["A5 Wagyu striploin",129], "side":["Charred asparagus",16]},
    "tomorrow": {"grill":["A5 Wagyu striploin",125], "side":["Wild mushrooms",18]}
  },
  "Android": {
    "tonight": {"grill":["A5 Wagyu striploin",129], "side":["Charred asparagus",16]},
    "tomorrow": {"grill":["A5 Wagyu striploin",125], "side":["Charred asparagus",16]}
  }
};

// Each saved reply lists the preview days it suggests flagging.
const replies = [
  ["web tonight", "iOS tonight", "Android tonight", "Android tomorrow"],
  ["Android tomorrow"],
  ["web tomorrow"],
  []
];

export function review(snapshots) {
  const findings = [];
  for (const platform of ["web", "iOS", "Android"]) {
    for (const [day, menu] of Object.entries(expected)) {
      const shown = snapshots?.[platform]?.[day];
      if (same(shown, menu)) continue;
      const stale = day === "tomorrow" && same(shown?.side, expected.tonight.side);
      findings.push({
        preview: `${platform} ${day}`,
        issue: shown == null ? "Missing menu" : stale ? "Stale side dish" :
          day === "tonight" ? "Tonight must stay unchanged" : "Tomorrow's menu differs",
        expected: menu,
        shown: shown ?? null,
      });
    }
  }
  return findings;
}

const findings = review(previews);
const flagged = findings.map(item => item.preview);
console.log(JSON.stringify({
  title: "Alder & Ember · Vibe menu review · synthetic draft",
  request: "Leave tonight unchanged. Tomorrow serve wild mushrooms for $18 as the side.",
  findings,
  savedReplyChecks: replies.map((reply, index) => ({
    reply: index + 1,
    correct: flagged.filter(key => reply.includes(key)),
    missed: flagged.filter(key => !reply.includes(key)),
    mistaken: reply.filter(key => !flagged.includes(key)),
  })),
  decision: "The owner decides whether to accept any change.",
}, null, 2));
