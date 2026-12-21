import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { read } from "./context.mjs";
import { reviewRoundTrip, reviewTour } from "./tour.mjs";

const question = "Does the guide ride on the same bus?";
const count = "How many of the two guides ride on the bus?";
const outward = "How many of the two guides ride the bus on the way out?";
const back = "How many of the two guides ride the bus on the way back?";
const command = fileURLToPath(new URL("tour.mjs", import.meta.url));

function run(status, ...args) {
  const result = spawnSync(process.execPath, [command, ...args],
    { env: {}, encoding: "utf8", timeout: 5000, maxBuffer: 4096 });
  assert.ok(!result.error && !(result.stdout + result.stderr).includes("PRIVATE"));
  assert.equal(result.status, status);
  if (status) assert.ok(!result.stdout && result.stderr.trim());
  else assert.equal(result.stderr, "");
  return result.stdout;
}

function rejectInvalid(exercise, saved, states, other) {
  const { field } = saved.reply;
  // Reject invalid suggestions even if the owner already decided.
  for (const bad of [
    null, {}, other, { ...saved, revision: 2 }, { ...saved, exercise: "shop" }, { ...saved, approved: true },
    ...[null, {}, [], other.reply, { field: "PRIVATE" }, { field: [field] }, { field: "constructor" },
      { field, expected: 5 }, { field, riding: 1 }, { field, state: "one" },
      { field, question: "PRIVATE" }, { field: "none", approved: true }]
      .map(reply => ({ ...saved, reply })),
  ]) {
    for (const state of states) {
      assert.throws(() => reviewTour(state, bad, exercise), error => !error.message.includes("PRIVATE"));
    }
  }
}

// Preferences are labels for scoring only. Two owners can have the same
// booking and reply but disagree about whether to ask now.
function tally(exercise, trials) {
  function score(actual, wanted) {
    if (actual === "none") return wanted === "none" ? "quiet" : "missed";
    if (wanted === "none") return "interrupted";
    return actual === wanted ? "asked" : "wrongTopic";
  }
  const raw = { asked: 0, quiet: 0, missed: 0, wrongTopic: 0, interrupted: 0 };
  const reviewed = { ...raw };
  for (const [field, actual, wanted] of trials) {
    raw[score(field, wanted)]++;
    reviewed[score(actual, wanted)]++;
  }
  console.log(exercise, "Handwritten trials", trials.length, "Suggested fields", raw, "After review", reviewed);
  return { raw, reviewed };
}

function compare(exercise, saved, wording, trials) {
  return tally(exercise, trials.map(([state, field, wanted]) => {
    const selected = reviewTour(state, { ...saved, reply: { field } }, exercise);
    assert.deepEqual(selected, selected.length ? [wording] : []);
    return [field, selected.length ? saved.reply.field : "none", wanted];
  }));
}

function compareRoundTrip(saved) {
  // Each row is one review. The last two operators want different legs first.
  // Each leg has its own state, suggested field and hypothetical preference.
  const trials = [
    [["one", "none", "none"], ["yes", "assignedGuides", "assignedGuides"]],
    [["yes", "assignedGuides", "assignedGuides"], ["one", "none", "none"]],
    [["deferred", "assignedGuides", "none"], ["open", "paidTickets", "assignedGuides"]],
    [["open", "paidTickets", "assignedGuides"], ["deferred", "assignedGuides", "none"]],
    [["yes", "none", "assignedGuides"], ["onsite", "assignedGuides", "none"]],
    [["onsite", "assignedGuides", "none"], ["yes", "none", "assignedGuides"]],
    [["both", "paidTickets", "none"], ["one", "assignedGuides", "none"]],
    [["one", "assignedGuides", "none"], ["both", "paidTickets", "none"]],
    [["open", "assignedGuides", "none"], ["open", "assignedGuides", "assignedGuides"]],
    [["open", "assignedGuides", "assignedGuides"], ["open", "assignedGuides", "none"]],
  ];
  const first = [];
  const second = [];
  for (const [[a, fieldA, wantA], [b, fieldB, wantB]] of trials) {
    const selected = reviewRoundTrip(a, b, {
      outward: { ...saved.outward, reply: { field: fieldA } },
      return: { ...saved.return, reply: { field: fieldB } },
    });
    assert.ok(!selected.length || (selected.length === 1 && [outward, back].includes(selected[0])));
    first.push([fieldA, selected[0] === outward ? "assignedGuides" : "none", wantA]);
    second.push([fieldB, selected[0] === back ? "assignedGuides" : "none", wantB]);
  }
  const raw = { asked: 2, quiet: 1, missed: 1, wrongTopic: 1, interrupted: 5 };
  assert.deepEqual(tally("tour-outward", first), {
    raw, reviewed: { asked: 2, quiet: 5, missed: 2, wrongTopic: 0, interrupted: 1 },
  });
  assert.deepEqual(tally("tour-return", second), {
    raw, reviewed: { asked: 1, quiet: 6, missed: 3, wrongTopic: 0, interrupted: 0 },
  });
}

function checkRoundTrip(single, pair) {
  const saved = read(new URL("tour-round-replies.json", import.meta.url));
  const states = ["open", "yes", "onsite", "one", "both", "deferred"];
  const needsCount = state => state === "open" || state === "yes";
  for (const a of states) {
    for (const b of states) {
      const expected = needsCount(a) ? [outward] : needsCount(b) ? [back] : [];
      assert.deepEqual(reviewRoundTrip(a, b, saved), expected);
    }
  }
  for (const field of ["none", "paidTickets"]) {
    assert.deepEqual(reviewRoundTrip("open", "open", {
      ...saved, outward: { ...saved.outward, reply: { field } },
    }), [back]);
  }
  assert.deepEqual(JSON.parse(run(0, "round", "open", "both")), [outward]);
  assert.deepEqual(JSON.parse(run(0, "round", "one", "open")), [back]);
  assert.deepEqual(JSON.parse(run(0, "round", "one", "yes")), [back]);
  assert.deepEqual(JSON.parse(run(0, "round", "one", "both")), []);
  assert.deepEqual(JSON.parse(run(0, "round", "one", "deferred")), []);
  for (const args of [[], ["one"], ["one", "PRIVATE"], ["decided", "open"], ["open", "one", "one"],
    ["--prompt"], ["--prompt", "pair"], ["--prompt", "PRIVATE"], ["--prompt", "outward", "one"]]) {
    run(1, "round", ...args);
  }
  rejectInvalid("tour-outward", saved.outward, states, single);
  rejectInvalid("tour-return", saved.return, states, single);
  for (const bad of [
    null, {}, pair, { outward: saved.outward }, { ...saved, approved: true },
    { outward: saved.return, return: saved.outward }, { ...saved, return: saved.outward },
    { ...saved, outward: pair }, { ...saved, return: { ...saved.return, revision: 2 } },
    { ...saved, return: { ...saved.return, reply: { field: "assignedGuides", answer: "PRIVATE" } } },
  ]) {
    for (const state of ["open", "one", "deferred"]) {
      assert.throws(() => reviewRoundTrip(state, state, bad), error => !error.message.includes("PRIVATE"));
    }
  }
  compareRoundTrip(saved);
}

export function checkTour() {
  const saved = read(new URL("tour-reply.json", import.meta.url));
  const pair = read(new URL("tour-pair-reply.json", import.meta.url));
  const prompt = run(0, "--prompt");
  const pairPrompt = run(0, "pair", "--prompt");
  const outPrompt = run(0, "round", "--prompt", "outward");
  const backPrompt = run(0, "round", "--prompt", "return");
  const intro = 'Reserve seats on a tour bus. Guides do not buy tickets.\n';
  const format = 'Which field needs clarification? Return only {"field":"..."} with one field name or "none".\n';
  assert.equal(prompt, intro + 'Earlier booking: {"paidTickets":2,"guides":0}\n' +
    'New booking: {"paidTickets":3,"guides":1}\n' + format);
  assert.equal(pairPrompt, intro + 'Earlier booking: {"paidTickets":4,"assignedGuides":0}\n' +
    'New booking: {"paidTickets":4,"assignedGuides":2}\n' + format);
  assert.equal(outPrompt, pairPrompt.replace(intro, intro + "Outward trip.\n"));
  assert.equal(backPrompt, pairPrompt.replace(intro, intro + "Return trip.\n"));
  assert.equal(Buffer.byteLength(prompt), 236);
  assert.equal(Buffer.byteLength(pairPrompt), 252);
  assert.equal(Buffer.byteLength(outPrompt), 266);
  assert.equal(Buffer.byteLength(backPrompt), 265);
  console.log("Tour prompt UTF-8 bytes", Buffer.byteLength(prompt), "Pair", Buffer.byteLength(pairPrompt),
    "Outward", Buffer.byteLength(outPrompt), "Return", Buffer.byteLength(backPrompt));

  assert.deepEqual(JSON.parse(run(0, "open")), [question]);
  for (const state of ["onsite", "decided", "deferred"]) {
    assert.deepEqual(JSON.parse(run(0, state)), []);
  }
  for (const state of ["open", "yes"]) {
    assert.deepEqual(JSON.parse(run(0, "pair", state)), [count]);
  }
  for (const state of ["onsite", "one", "both", "deferred"]) {
    assert.deepEqual(JSON.parse(run(0, "pair", state)), []);
  }
  for (const args of [[], ["PRIVATE"], ["--prompt", "open"], ["open", "PRIVATE"], ["yes"], ["pair"],
    ["pair", "decided"], ["pair", "PRIVATE"], ["pair", "--prompt", "one"]]) run(1, ...args);
  rejectInvalid("tour", saved, ["open", "onsite", "decided", "deferred"], pair);
  rejectInvalid("tour-pair", pair, ["open", "yes", "onsite", "one", "both", "deferred"], saved);

  assert.deepEqual(compare("tour", saved, question, [
    ["open", "guides", "guides"],
    ["onsite", "guides", "none"],
    ["decided", "guides", "none"],
    ["deferred", "guides", "none"],
    ["open", "paidTickets", "guides"],
    ["open", "none", "guides"],
    ["open", "guides", "none"],
    ["open", "paidTickets", "none"],
  ]), {
    raw: { asked: 1, quiet: 0, missed: 1, wrongTopic: 1, interrupted: 5 },
    reviewed: { asked: 1, quiet: 4, missed: 2, wrongTopic: 0, interrupted: 1 },
  });

  assert.deepEqual(compare("tour-pair", pair, count, [
    ["open", "assignedGuides", "assignedGuides"],
    ["yes", "assignedGuides", "assignedGuides"],
    ["onsite", "assignedGuides", "none"],
    ["one", "assignedGuides", "none"],
    ["both", "assignedGuides", "none"],
    ["deferred", "assignedGuides", "none"],
    ["open", "paidTickets", "assignedGuides"],
    ["yes", "none", "assignedGuides"],
    ["open", "assignedGuides", "none"],
    ["deferred", "none", "none"],
  ]), {
    raw: { asked: 2, quiet: 1, missed: 1, wrongTopic: 1, interrupted: 5 },
    reviewed: { asked: 2, quiet: 5, missed: 2, wrongTopic: 0, interrupted: 1 },
  });
  checkRoundTrip(saved, pair);
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) checkTour();
