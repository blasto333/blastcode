import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL("./", import.meta.url));
const tmp = mkdtempSync(join(tmpdir(), "spec check-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
const spec = read("shop.json");
const report = read("results.json");
const proposal = read("proposal.json");

function read(name) {
  return JSON.parse(readFileSync(join(here, name), "utf8"));
}

function write(data, name = "input.json") {
  const file = join(tmp, name);
  writeFileSync(file, typeof data === "string" ? data : JSON.stringify(data));
  return file;
}

function run(code, ...args) {
  const result = spawnSync(process.execPath, ["check.mjs", ...args], { cwd: here, encoding: "utf8", timeout: 5000 });
  if (result.error) throw result.error;
  assert.equal(result.status, code, result.stderr + result.stdout);
  const reply = JSON.parse(result.stdout);
  if (code === 1) assert.equal(reply.state, "invalid");
  return reply;
}

test("the full class stays an open question until a person records a new example", () => {
  const room = read("room.json");
  const actual = read("room-results.json");
  const draft = read("room-proposal.json");
  assert.deepEqual(run(0, "room.json", "--results", "room-results.json"),
    { state: "examples-match", examples: 2 });
  assert.deepEqual(run(3, "room.json", "--proposal", "room-proposal.json"),
    { state: "review-needed", scenario: "full", changes: [] });
  run(1, "room-proposal.json");
  run(1, "room.json", "--results", "room-proposal.json");
  run(1, "room.json", "--proposal", write({ ...draft, expected: 0 }));
  run(1, "room.json", "--proposal", write({ ...draft, approved: true }));
  run(1, write({ ...room, examples: [...room.examples, draft] }));

  // Simulate a separate human decision in the next revision.
  const full = { id: "full", rule: "A full class has no seats left.", inputs: { guests: 5 }, expected: 0 };
  const candidate = write({ ...room, revision: 2, examples: [...room.examples, full] }, "candidate.json");
  const next = write({ ...actual, revision: 2, results: [...actual.results, { id: "full", actual: 0 }] });
  const changes = run(3, candidate, "--against", "room.json", "--results", next).changes;
  assert.ok(changes.includes("Added full"));
  assert.deepEqual(run(0, candidate, "--results", next), { state: "examples-match", examples: 3 });
  run(1, candidate, "--results", "room-results.json");
  run(1, candidate, "--proposal", "room-proposal.json");
  assert.deepEqual(read("room.json"), room);
});

test("reject overbooking, integer overflow and stale class reports", () => {
  const room = read("room.json");
  const actual = read("room-results.json");
  const draft = read("room-proposal.json");
  for (const guests of [-1, 6, 4294967296, 9007199254740992]) {
    run(1, "room.json", "--proposal", write({ ...draft, inputs: { guests } }));
    run(1, write({ ...room, examples: [{ ...room.examples[0], inputs: { guests } }] }));
    run(1, "room.json", "--results", write({ ...actual, results: [
      { id: "start", actual: guests }, actual.results[1],
    ] }));
  }
  run(1, write({ ...room, inputs: { guests: { min: 0, max: 4294967296 } } }));
  run(1, "room.json", "--results", write({ ...actual, revision: 2 }));
  run(1, "room.json", "--proposal", write({ ...draft, revision: 2 }));
  const wrong = { ...actual, results: [actual.results[0], { id: "two", actual: 4 }] };
  assert.deepEqual(run(4, "room.json", "--results", write(wrong)), { state: "mismatch", failed: ["two"] });
});

test("validate, compare and replay without depending on report order", () => {
  assert.equal(run(0, "shop.json").state, "valid");
  const reordered = { ...spec, examples: [...spec.examples].reverse() };
  assert.equal(run(0, write(reordered), "--against", "shop.json").state, "valid");
  const reversed = { ...report, results: [...report.results].reverse() };
  assert.deepEqual(run(0, "shop.json", "--results", write(reversed)), { state: "examples-match", examples: 2 });
  const mismatch = { ...report, results: [{ id: "discount", actual: 401 }, report.results[1]] };
  assert.deepEqual(run(4, "shop.json", "--results", write(mismatch)), { state: "mismatch", failed: ["discount"] });
});

test("reject malformed, contradictory, duplicate or ambiguous specs", () => {
  const [first, second] = spec.examples;
  for (const change of [
    { version: 2 }, { revision: 0 }, { command: "run" }, { examples: [] },
    { examples: [first, { ...second, id: first.id }] },
    { examples: [first, { ...second, inputs: { pct: 20, cents: 500 } }] },
    { examples: [{ ...first, inputs: { cents: 12, pct: 101 } }] },
    { examples: [{ ...first, inputs: { cents: 12 } }] },
    { examples: [{ ...first, expected: 4294967296 }] },
    { examples: [{ ...first, expected: "400" }] },
    { output: { min: 10, max: 9 } }, { purpose: "hidden\u202e" },
  ]) run(1, write({ ...spec, ...change }));
  for (const raw of ["-0", "4e2", "400.00000000000001", '399,"exp\\u0065cted":400']) {
    run(1, write(JSON.stringify(spec).replace('"expected":400', '"expected":' + raw)));
  }
  run(1, write(" ".repeat(65537)));
  run(1, write("{"));
  run(1, "--results");
  run(1, "shop.json", "--against", "shop.json", "--against", "shop.json");
});

test("check a trusted baseline independently of results", () => {
  run(1, "shop.json", "--against", "shop.json");
  const [first, second] = spec.examples;
  for (const edited of [
    { revision: 2 }, { purpose: "New purpose" }, { operation: "other" },
    { inputs: { ...spec.inputs, pct: { min: 0, max: 99 } } },
    { examples: [first] }, { examples: [{ ...first, expected: 401 }, second] },
    { examples: [{ ...first, rule: "New rule" }, second] },
    { examples: [first, second, { ...first, id: "extra", inputs: { cents: 123, pct: 50 } }] },
  ]) {
    const result = run(3, write({ ...spec, ...edited }), "--against", "shop.json", "--results", "results.json");
    assert.equal(result.state, "review-needed");
    assert.ok(result.changes.length > 0);
  }
});

test("reject stale or incomplete reports and check each ID exactly once", () => {
  const [first, second] = report.results;
  for (const edit of [
    { operation: "other" }, { version: 2 }, { revision: 2 }, { results: [second] },
    { results: [first, first] }, { results: [first, { id: "missing", actual: 0 }] },
    { results: [first, { ...second, actual: "0" }] }, { results: [first, { ...second, expected: 0 }] },
  ]) run(1, "shop.json", "--results", write({ ...report, ...edit }));
});

test("proposals cannot provide answers, change examples or count as results", () => {
  const draft = run(3, "shop.json", "--proposal", "proposal.json");
  assert.equal(draft.state, "review-needed");
  assert.equal(draft.scenario, "full");
  for (const edit of [
    { expected: 0 }, { approved: true }, { revision: 2 }, { scenario: "empty" },
    { question: "\n" }, { inputs: { cents: 500, pct: 20 } }, { inputs: { cents: 0, pct: 120 } },
  ]) run(1, "shop.json", "--proposal", write({ ...proposal, ...edit }));
  run(1, "shop.json", "--results", "proposal.json");
  run(1, "shop.json", "--proposal", "proposal.json", "--results", "results.json");
  assert.deepEqual(read("shop.json"), spec);
  assert.deepEqual(read("proposal.json"), proposal);
});
