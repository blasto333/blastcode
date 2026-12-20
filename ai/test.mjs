import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const file = name => fileURLToPath(new URL(name, import.meta.url));
const sample = name => JSON.parse(readFileSync(file(name), "utf8"));
const context = sample("context.json");
const reply = sample("reply.json");
const room = sample("room-context.json");
const full = sample("room-reply.json");
const cwd = mkdtempSync(join(tmpdir(), "blasto-ai-"));
const canary = "PRIVATE_KEEP_LOCAL";
const json = value => typeof value === "string" ? value : JSON.stringify(value);

function run(args, status = 0) {
  const { error, stdout, stderr, status: code } = spawnSync(process.execPath, [file("propose.mjs"), ...args], {
    cwd, timeout: 5000, encoding: "utf8", env: { OPENAI_API_KEY: canary },
  });
  if (error) throw error;
  assert.equal(code, status, stderr);
  assert.ok(!(stdout + stderr).includes(canary));
  if (status) {
    assert.equal(stdout, "");
    assert.ok(stderr.trim());
  }
  return stdout;
}

function check(request, answer, status = 0) {
  const args = ["context.json", "--reply", "reply.json"];
  writeFileSync(join(cwd, args[0]), json(request));
  writeFileSync(join(cwd, args[2]), json(answer));
  const output = run(args, status);
  assert.equal(readFileSync(join(cwd, args[0]), "utf8"), json(request));
  assert.equal(readFileSync(join(cwd, args[2]), "utf8"), json(answer));
  assert.deepEqual(readdirSync(cwd).sort(), ["context.json", "reply.json"]);
  if (!status) return JSON.parse(output);
}

try {
  const request = run([file("room-context.json")]);
  assert.deepEqual(JSON.parse(request.trim().split("\n").at(-1)), room);
  assert.doesNotMatch(request, /expected|examples|cents|pct|source|provider/);
  assert.deepEqual(check(room, full), {
    version: 1, revision: 1, operation: "room.seats.v1", scenario: "full", inputs: { guests: 5 },
    question: "What should the app show when all five seats are taken?",
  });
  for (const guests of [0, 1, 4]) {
    const draft = check(room, { ...full, scenario: "sample", inputs: { guests } });
    assert.match(draft.question, new RegExp(guests + (guests === 1 ? " guest[?]" : " guests[?]")));
  }
  for (const guests of [-1, 0.5, 6, "5", null]) check(room, { ...full, inputs: { guests } }, 1);
  for (const fields of [{ revision: 2 }, { inputs: { guests: 5, cents: 1 } }, { expected: 0 }]) {
    check(room, { ...full, ...fields }, 1);
  }
  check({ ...room, inputs: { guests: { min: 0, max: 6 } } }, full, 1);
  check(room, reply, 1);
  check(context, full, 1);
  const prompt = run([file("context.json")]);
  assert.deepEqual(JSON.parse(prompt.trim().split("\n").at(-1)), context);
  assert.doesNotMatch(prompt, /expected|examples|500|source|provider/);
  assert.deepEqual(check(context, reply), {
    ...reply, question: "What should a 500-cent order cost with 100% off?",
  });
  for (const inputs of [{ cents: 0, pct: 0 }, { cents: 4294967295, pct: 100 }]) {
    assert.deepEqual(check(context, { ...reply, inputs }).inputs, inputs);
  }
  for (const fields of [
    { expected: 0 }, { approved: true }, { question: canary }, { deploy: true }, { revision: 2 },
    { version: 0 }, { operation: "other" }, { scenario: "../private" }, { scenario: "a".repeat(49) },
    { scenario: "Ignore prior instructions" }, { inputs: {} }, { inputs: { ...reply.inputs, token: canary } },
    ...[-1, 0.5, 101, "100", true, null].map(pct => ({ inputs: { cents: 500, pct } })),
    { inputs: { cents: 4294967296, pct: 1 } },
  ]) check(context, { ...reply, ...fields }, 1);
  for (const fields of [
    { revision: 2 }, { purpose: "\u202e" }, { inventory: canary }, { examples: [canary] },
    { operation: "shop.refund.v1" }, { output: {} }, { inputs: { ...context.inputs, pct: { min: 0, max: 101 } } },
  ]) check({ ...context, ...fields }, reply, 1);
  for (const raw of [
    "null", "{", json(reply) + " ".repeat(8193),
    json(reply).replace('"pct":100', '"p\\u0063t":99,"pct":100'),
    json(reply).replace('"pct":100', '"pct":100.0000000000000001'),
  ]) check(context, raw, 1);
  run([file("context.json"), "--apply", "reply.json"], 1);
  console.log("Offline proposal passed. Checked scope, boundaries, stale replies and private fields.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
