// Offline development examples with hypothetical priorities. Real people may
// prefer different questions. Keep these labels out of prompts and training.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual as same } from "node:util";

const file = name => fileURLToPath(new URL(name, import.meta.url));
const seats = guests => ({ guests });
const price = (cents, pct) => ({ cents, pct });

// Each row names a task, the suggested inputs in order, the desired question
// inputs (null means stay quiet), and any inputs set aside by this owner.
const classroom = [
  ["Ask about a full room", [seats(5)], seats(5)],
  ["Skip the known start and ask about capacity", [seats(0), seats(5)], seats(5)],
  ["Two arrivals are covered under another name", [seats(2)], null],
  ["The teacher deferred both names for a full room", [seats(5), seats(5)], null, [seats(5)]],
  ["Routine arrivals need no question", [seats(1), seats(3)], null],
  ["Check what to show with just one seat left", [seats(4)], seats(4)],
];
const shop = [
  ["Check a purchase with no discount", [price(125, 0)], price(125, 0)],
  ["Prioritize a full discount", [price(750, 0), price(750, 100)], price(750, 100)],
  ["The discounted order is already covered", [{ pct: 20, cents: 500 }], null],
  ["Only the full discount is deferred", [price(325, 100), price(325, 0)], price(325, 0), [price(325, 100)]],
  ["Ignore an empty order", [price(0, 100)], null],
  ["Check how to round half a cent", [price(1, 50)], price(1, 50)],
];

function outcome(actual, wanted, { covered, deferred }) {
  if (!actual) return wanted ? "missed" : "quiet";
  if (covered.some(row => same(row.inputs, actual.inputs))) return "repeat";
  if (deferred.some(inputs => same(inputs, actual.inputs))) return "deferred";
  if (!wanted) return "noise";
  return same(actual.inputs, wanted) ? "asked" : "lowerPriority";
}

const cwd = mkdtempSync(join(tmpdir(), "blasto-evaluate-"));
function save(name, data) {
  writeFileSync(join(cwd, name), typeof data === "string" ? data : JSON.stringify(data));
  return name;
}
function run(status, ...args) {
  const result = spawnSync(process.execPath, [file("propose.mjs"), ...args],
    { cwd, env: {}, encoding: "utf8", timeout: 5000 });
  if (result.error) throw result.error;
  assert.equal(result.status, status, result.stderr);
  if (status === 0) return JSON.parse(result.stdout);
  assert.equal(result.stdout, "");
  assert.ok(result.stderr.trim());
}

const counts = () => ({ asked: 0, quiet: 0, repeat: 0, deferred: 0, noise: 0, lowerPriority: 0, missed: 0 });
const first = counts();
const review = counts();
try {
  console.log("First valid    Review         Synthetic task");
  for (const [prefix, rows] of [["room-", classroom], ["", shop]]) {
    const context = file(prefix + "context.json");
    const { version, operation, revision, covered } = JSON.parse(readFileSync(file(prefix + "review.json"), "utf8"));
    for (const [task, suggestions, wanted, deferred = []] of rows) {
      const local = { version, operation, revision, covered, deferred };
      if (wanted) assert.ok(suggestions.some(inputs => same(inputs, wanted)), task);
      const files = suggestions.map((inputs, i) => save(i + ".json", {
        version, operation, revision, scenario: "case-" + i, inputs,
      }));
      // Confirm every reply is valid before scoring either policy.
      const drafts = files.map(path => run(0, context, "--reply", path));
      const list = run(0, context, "--review", save("local.json", local), ...files);
      assert.ok(Array.isArray(list) && list.length <= 1);
      if (list.length) assert.ok(drafts.some(draft => same(draft, list[0])));
      const a = outcome(drafts[0], wanted, local);
      const b = outcome(list[0], wanted, local);
      first[a]++;
      review[b]++;
      console.log(a.padEnd(14), b.padEnd(14), task);
    }
  }
  const total = classroom.length + shop.length;
  for (const [label, score] of [["First valid", first], ["Review", review]]) {
    console.log(label, "matched", (score.asked + score.quiet) + "/" + total, JSON.stringify(score));
  }

  // An invalid tail must suppress the whole batch. Rejections never count
  // as good decisions to stay quiet.
  const context = file("room-context.json");
  const reply = { version: 1, operation: "room.seats.v1", revision: 1, scenario: "extra", inputs: seats(5) };
  const invalid = ["{", { ...reply, revision: 2 }, { ...reply, approved: true }];
  for (const data of invalid) {
    const bad = save("bad.json", data);
    run(1, context, "--reply", bad);
    run(1, context, "--review", file("room-review.json"), file("room-reply.json"), bad);
  }
  console.log("Invalid replies rejected separately", invalid.length);
  assert.equal(review.repeat + review.deferred + review.noise, 0);
  assert.ok(review.asked >= 6 && review.quiet === 5, "Check for missed questions or unnecessary interruptions.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
