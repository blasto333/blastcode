// These decisions are synthetic. Only the owner can review an actual candidate.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const file = name => fileURLToPath(new URL(name, import.meta.url));
const sample = name => JSON.parse(readFileSync(file(name), "utf8"));
const room = sample("room-context.json");
const teacher = sample("room-decisions.json");
const [start, two] = teacher.decisions;
const canary = "SECRET_STAYS_LOCAL";
const shop = sample("context.json");
const free = { id: "free", cents: 0, pct: 20, totalCents: 0 };
const order = { ...teacher, operation: shop.operation, decisions: [free] };
const cwd = mkdtempSync(join(tmpdir(), "blasto-define-"));

function attempt(context, decisions, status = 1, script = "define.mjs") {
  const args = [context, decisions].map((data, index) => {
    const path = join(cwd, index + ".json");
    writeFileSync(path, typeof data === "string" ? data : JSON.stringify(data));
    return path;
  });
  const files = () => readdirSync(cwd).map(name => [name, readFileSync(join(cwd, name), "utf8")]);
  const before = files();
  if (script === "propose.mjs") args.splice(1, 0, "--reply");
  const r = spawnSync(process.execPath, [file(script), ...args], {
    cwd, timeout: 5000, encoding: "utf8", env: { OPENAI_API_KEY: canary },
  });
  assert.deepEqual(files(), before);
  assert.equal(r.status, status, r.stderr);
  assert.ok(!(r.stderr + r.stdout).includes(canary));
  if (!status) return JSON.parse(r.stdout);
  assert.equal(r.stdout, "");
  assert.ok(r.stderr.trim());
}

try {
  const spec = attempt(room, teacher, 0);
  assert.deepEqual(spec, { ...room, examples: [
    { id: "start", rule: "After 0 arrivals, show 5 seats left.", inputs: { guests: 0 }, expected: 5 },
    { id: "two", rule: "After 2 arrivals, show 3 seats left.", inputs: { guests: 2 }, expected: 3 },
  ] });
  // The tool records what the owner asked for, even when the app disagrees.
  const different = { ...teacher, decisions: [{ ...two, seatsLeft: 1 }] };
  assert.equal(attempt(room, different, 0).examples[0].rule, "After 2 arrivals, show 1 seat left.");
  assert.equal(attempt(shop, order, 0).examples[0].expected, 0);
  const cent = { ...order, decisions: [{ id: "tiny", cents: 1, pct: 50, totalCents: 1 }] };
  assert.equal(attempt(shop, cent, 0).examples[0].rule, "With 50% off an order of 1 cent, charge 1 cent.");
  attempt(sample("catalog-context.json"), { version: 3, operation: "catalog.price.v1", baseRevision: 0,
    decisions: [{ id: "lookup", item: 1, totalCents: 0 }] });
  attempt({ ...room, purpose: canary }, teacher);
  for (const missing of [undefined, null, true, "0", -1, 4294967296]) {
    attempt(shop, { ...order, decisions: [{ ...free, totalCents: missing }] });
  }
  for (const bad of [
    [], {}, [start, start], [start, { ...two, id: start.id }], [start, { ...start, id: "alias" }],
    [two, { ...start, guests: 6 }], [{ ...start, seatsLeft: 6 }], [{ ...start, id: "../file" }],
    [{ ...two, actual: canary }], [{ ...two, rule: canary }], [{ ...two, approved: true }],
    [{ id: "two", guests: 2 }], [null], [free],
  ]) attempt(room, { ...teacher, decisions: bad });
  for (const invalid of [
    order, sample("room-addition.json"), sample("room-reply.json"), sample("room-review.json"), spec,
    { ...teacher, results: canary }, { ...teacher, version: 2 }, { ...teacher, baseRevision: false },
    JSON.stringify(teacher).replace('"seatsLeft":3', '"seatsLeft":3.0000000000000001'),
    JSON.stringify(teacher).replace('"seatsLeft":3', '"seatsLeft":2,"seatsLeft":3'),
  ]) attempt(room, invalid);
  attempt({ ...room, revision: 2 }, teacher);
  attempt({ ...room, inputs: { guests: { min: 0, max: 4 } } }, teacher);
  attempt(room, teacher, 1, "propose.mjs");
  attempt(room, spec, 1, "propose.mjs");
  console.log("Drafts use explicit owner numbers. No measured results, replies, missing answers or duplicate cases accepted.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
