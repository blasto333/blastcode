// Offline class drafts. Run with Node 24 using node ai/job_079.mjs.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const scratch = join(root, ".scratch");
mkdirSync(scratch, { recursive: true });
const work = mkdtempSync(join(scratch, "job-079-"));
const read = path => JSON.parse(readFileSync(resolve(root, path), "utf8"));

function save(name, data) {
  const path = join(work, name);
  writeFileSync(path, JSON.stringify(data), { flag: "wx" });
  return path;
}

// Node 20's JSON source flag does not reach the nested Spec checker.
// On that runtime use the locally installed Bun with installs disabled.
const useBun = process.versions.bun || process.versions.node.startsWith("20.");
const runtime = useBun && !process.versions.bun ? "bun" : process.execPath;

function run(status, ...args) {
  const result = spawnSync(runtime, useBun ? ["--no-install", ...args] : args, {
    cwd: root, encoding: "utf8", timeout: 10000,
    env: { PATH: process.env.PATH, HOME: work, TMPDIR: work },
  });
  if (result.error) throw result.error;
  assert.equal(result.status, status, result.stderr);
  if (status === 1) {
    assert.equal(result.stdout, "");
    return result.stderr;
  }
  return JSON.parse(result.stdout);
}

function extend(context, decisions, baseline, revision, added) {
  const before = read(baseline);
  const draft = run(0, "ai/define.mjs", context, decisions, "--extend", baseline);
  assert.deepEqual(draft, { ...before, revision, examples: [...before.examples, added] });
  const path = save(`draft-${revision}.json`, draft);
  assert.deepEqual(run(3, "spec/check.mjs", path, "--against", baseline, "--plan"),
    { state: "review-needed" });
  assert.deepEqual(read(baseline), before);
  return path;
}

try {
  const base = "spec/room.blastospec";
  const context = "ai/room-context.json";
  const first = "ai/room-addition.json";
  assert.equal(read(base).revision, 1);
  assert.deepEqual(read(base).examples.map(row => row.id), ["start", "two"]);
  const draft2 = extend(context, first, base, 2, {
    id: "one", rule: "After 1 arrival, show 4 seats left.", inputs: { guests: 1 }, expected: 4,
  });

  // Only the revision changes in the brief. The second choice is synthetic.
  const current = save("context-2.json", { ...read(context), revision: 2 });
  const second = save("second.json", {
    version: 1, operation: "room.seats.v1", baseRevision: 2,
    decisions: [{ id: "three", guests: 3, seatsLeft: 2 }],
  });
  const draft3 = extend(current, second, draft2, 3, {
    id: "three", rule: "After 3 arrivals, show 2 seats left.", inputs: { guests: 3 }, expected: 2,
  });

  // Keep the context current so the stale decision itself must fail.
  const beforeReplay = read(draft2);
  assert.match(run(1, "ai/define.mjs", current, first, "--extend", draft2), /operation and base revision/);
  const repeated = save("repeated.json", { ...read(first), baseRevision: 2 });
  assert.match(run(1, "ai/define.mjs", current, repeated, "--extend", draft2), /new ID and new inputs/);
  assert.deepEqual(read(draft2), beforeReplay);

  // Review a fresh suggestion against revision 3. Keep rules and answers local.
  const { examples, ...brief } = read(draft3);
  const covered = examples.map(({ id, inputs }) => ({ id, inputs }));
  const local = save("review-3.json", { ...read("ai/room-review.json"), revision: 3, covered });
  const full = { version: 1, operation: "room.seats.v1", revision: 3, scenario: "full", inputs: { guests: 5 } };
  const review = ["ai/propose.mjs", save("context-3.json", brief), "--review", local, save("full-3.json", full)];
  assert.deepEqual(run(0, ...review), [{ ...read("spec/room-proposal.json"), revision: 3 }]);
  assert.match(run(1, ...review, "ai/room-reply.json"), /operation and revision/);
  const mistaken = save("answered.json", { ...full, expected: 1 });
  assert.match(run(1, ...review, mistaken), /Unexpected fields/);

  console.log("Class revisions 1 → 2 → 3 kept the order", examples.map(row => row.id).join(", "));
  console.log("Both replays rejected. Both drafts need review. Five arrivals remain open.");
} finally {
  rmSync(work, { recursive: true, force: true });
}
