import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { read } from "./context.mjs";
import { reviewTour } from "./tour.mjs";

const question = "Does the guide ride on the same bus?";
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

export function checkTour() {
  const saved = read(new URL("tour-reply.json", import.meta.url));
  const prompt = run(0, "--prompt");
  assert.equal(Buffer.byteLength(prompt), 236);
  assert.equal(prompt, 'Reserve seats on a tour bus. Guides do not buy tickets.\n' +
    'Earlier booking: {"paidTickets":2,"guides":0}\nNew booking: {"paidTickets":3,"guides":1}\n' +
    'Which field needs clarification? Return only {"field":"..."} with one field name or "none".\n');
  assert.deepEqual(JSON.parse(run(0, "open")), [question]);
  for (const state of ["onsite", "decided", "deferred"]) {
    assert.deepEqual(JSON.parse(run(0, state)), []);
  }
  for (const args of [[], ["PRIVATE"], ["--prompt", "open"], ["open", "PRIVATE"]]) run(1, ...args);

  // Reject invalid suggestions even if the owner already decided.
  for (const bad of [
    null, {}, { ...saved, revision: 2 }, { ...saved, exercise: "shop" }, { ...saved, approved: true },
    ...[null, {}, [], { field: "PRIVATE" }, { field: ["guides"] }, { field: "guides", expected: 4 },
      { field: "guides", question: "PRIVATE" }, { field: "none", approved: true }]
      .map(reply => ({ ...saved, reply })),
  ]) {
    for (const state of ["open", "onsite", "decided", "deferred"]) {
      assert.throws(() => reviewTour(state, bad), error => !error.message.includes("PRIVATE"));
    }
  }

  // Preferences are labels for scoring only. Two owners can have the same
  // booking and reply but disagree about whether to ask now.
  const trials = [
    ["open", "guides", "guides"],
    ["onsite", "guides", "none"],
    ["decided", "guides", "none"],
    ["deferred", "guides", "none"],
    ["open", "paidTickets", "guides"],
    ["open", "none", "guides"],
    ["open", "guides", "none"],
    ["open", "paidTickets", "none"],
  ];
  function score(actual, wanted) {
    if (actual === "none") return wanted === "none" ? "quiet" : "missed";
    return actual === wanted ? "asked" : "wrong";
  }
  const raw = { asked: 0, quiet: 0, missed: 0, wrong: 0 };
  const reviewed = { ...raw };
  for (const [state, field, wanted] of trials) {
    const selected = reviewTour(state, { ...saved, reply: { field } });
    assert.deepEqual(selected, selected.length ? [question] : []);
    raw[score(field, wanted)]++;
    reviewed[score(selected.length ? "guides" : "none", wanted)]++;
  }
  assert.deepEqual(raw, { asked: 1, quiet: 0, missed: 1, wrong: 6 });
  assert.deepEqual(reviewed, { asked: 1, quiet: 4, missed: 2, wrong: 1 });
  console.log("Tour prompt UTF-8 bytes", Buffer.byteLength(prompt), "Handwritten trials", trials.length,
    "Suggested fields", raw, "After review", reviewed);
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) checkTour();
