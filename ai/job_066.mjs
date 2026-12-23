// Run the saved class replies through the offline CLI with node ai/job_066.mjs.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { closeSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const file = name => fileURLToPath(new URL(name, import.meta.url));
const sample = name => JSON.parse(readFileSync(file(name), "utf8"));
const full = sample("room-reply.json");
const owner = sample("room-review.json");
const question = { ...full, question: "What should the app show when all five seats are taken?" };
// Node 20 needs the JSON reviver's source text enabled for context.mjs.
const flags = process.versions.node.startsWith("20.") ? ["--harmony-json-parse-with-source"] : [];
const scratch = file("../.scratch/");
mkdirSync(scratch, { recursive: true });
const cwd = mkdtempSync(join(scratch, "job-066-"));

function save(name, data) {
  writeFileSync(join(cwd, name), JSON.stringify(data), { flag: "wx" });
  return name;
}

function check(name, replies, expected, local = "review.json") {
  const args = [...flags, file("propose.mjs"), file("room-context.json"), "--review", local, ...replies];
  // Capture both streams in regular files so the check also works without IPC sockets.
  const out = join(cwd, name + ".out");
  const err = join(cwd, name + ".err");
  const streams = [];
  try {
    for (const path of [out, err]) streams.push(openSync(path, "wx"));
    const run = spawnSync(process.execPath, args, { cwd, env: {}, stdio: ["ignore", ...streams], timeout: 5000 });
    if (run.error) throw run.error;
    const stdout = readFileSync(out, "utf8");
    const stderr = readFileSync(err, "utf8");
    if (expected instanceof RegExp) {
      assert.equal(run.status, 1, name);
      assert.equal(stdout, "", name);
      assert.match(stderr, expected, name);
      assert.ok(!stderr.includes(question.question), name);
    } else {
      assert.equal(run.status, 0, name + " " + stderr);
      assert.equal(stderr, "", name);
      assert.deepEqual(JSON.parse(stdout), expected, name);
    }
  } finally {
    for (const fd of streams) closeSync(fd);
  }
}

try {
  save("review.json", owner);
  const quiet = Array.from({ length: 63 }, (_, i) => save(`case-${i}.json`, {
    ...full, scenario: `case-${i}`, inputs: { guests: i % 5 },
  }));
  const capacity = save("full.json", full);
  const batch = [...quiet, capacity];
  check("first-63", quiet, []);
  check("useful-64th", batch, [question]);
  const paused = save("paused.json", { ...owner, deferred: [...owner.deferred, full.inputs] });
  check("deferred", batch, [], paused);

  // Put capacity at 63. Adding a mistaken answer to the covered last reply
  // must suppress the question that the same batch otherwise produces.
  const prefix = [...quiet.slice(0, 62), capacity];
  const covered = { ...full, scenario: "again", inputs: { guests: 2 } };
  const extra = save("again.json", covered);
  check("covered-64th", [...prefix, extra], [question]);
  const mistaken = save("mistaken.json", { ...covered, expected: 4 });
  check("invalid-64th", [...prefix, mistaken], /^Unexpected fields\./);
  check("valid-65th", [...batch, extra], /up to 64 replies/);
  console.log("Reply 64 raised the full-class question unless deferred.");
  console.log("An invalid reply at 64 and a valid reply at 65 each stopped the draft.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
