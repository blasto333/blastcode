// Compile the same reviewed cases for Linux and WASI. No Python, models or remote services.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

assert.equal(process.argv.length, 4, "usage: node policies.mjs CLI IMPORTER");
const [cli, importer] = process.argv.slice(2).map(path => resolve(path));
const wasi = fileURLToPath(new URL("../../../tests/wasi.mjs", import.meta.url));
const example = path => readFileSync(new URL("../examples/" + path, import.meta.url), "utf8");
const cwd = mkdtempSync(join(tmpdir(), "blasto agreements-"));

function run(command, args, status = 0) {
  const result = spawnSync(command, args, { cwd, encoding: "utf8", timeout: 60_000 });
  if (result.error) throw result.error;
  const label = [command, ...args].join(" ") + "\n" + result.stderr;
  if (status === "overflow") {
    assert.ok(result.status > 0, label);
    assert.match(result.stderr, /overflow/i);
    assert.equal(result.stdout, "", "No partial decision should escape");
  } else {
    assert.equal(result.status, status, label);
  }
  return result.stdout;
}

function generate(policy, data, status = 0, flags = []) {
  writeFileSync(join(cwd, "rules.agreement"), policy);
  writeFileSync(join(cwd, "case.json"), data);
  return run(importer, ["rules.agreement", "case.json", ...flags], status);
}

function evaluate(policy, data, status = 0, flags = []) {
  writeFileSync(join(cwd, "check.blasto"), generate(policy, data, 0, flags));
  const release = status === "overflow" ? ["--release"] : [];
  run(cli, ["build", "check.blasto", ...release, "-o", "check"]);
  run(cli, ["build", "check.blasto", ...release, "--target", "wasm32-wasip1", "-o", "check.wasm"]);
  const native = run(join(cwd, "check"), [], status);
  const wasm = run(process.execPath, ["--no-warnings", wasi, "check.wasm"], status);
  assert.equal(wasm, native);
  if (status === "overflow") return;
  const [rows, winners, ...end] = native.split("\n");
  assert.deepEqual(end, [""]);
  return { rows: JSON.parse(rows), winners };
}

try {
  const shipping = example("shipping/policy.agreement");
  const quotes = example("shipping/case.json");
  const before = evaluate(shipping, quotes);
  assert.equal(before.winners, "bike");
  assert.deepEqual(before.rows.map(r => [r.id, r.status, r.failed, r.matched]), [
    ["bike", "allowed", "", "routine"],
    ["van", "allowed", "", "routine"],
    ["rush", "needs_approval", "", ""],
    ["cheap", "rejected", "on_time,protection", "routine"],
  ]);
  const after = evaluate(example("shipping/proposed.agreement"), quotes);
  assert.equal(after.winners, "bike");
  assert.deepEqual(after.rows, before.rows.map(row =>
    row.id === "rush" ? { ...row, status: "allowed", matched: "routine" } : row));

  const credit = evaluate(example("credit/policy.agreement"), example("credit/case.json"));
  assert.equal(credit.winners, "studio_credit");
  assert.deepEqual(credit.rows.map(r => [r.id, r.status, r.failed]), [
    ["studio_credit", "allowed", ""],
    ["cash_refund", "needs_approval", ""],
    ["partial_credit", "rejected", "full_amount"],
    ["deny", "rejected", "refund_due"],
  ]);

  // Direct fact literals and embedded option JSON must round-trip the same text.
  const label = 'Éva "Tea"\\\n\t${price} ` // ); return true;';
  const policy = `policy Scores
purpose "Sort signed scores."
fact label: text
option label: text
option points: int
require known: fact.label == option.label
allow eligible: -5 <= option.points < 0
prefer high: maximize option.points`;
  const data = JSON.stringify({ facts: { label }, options: {
    z: { label, points: -2 }, lower: { label, points: -3 },
    a: { label, points: -2 }, best: { label: "different", points: -1 },
  } });
  const tied = evaluate(policy, data);
  assert.equal(tied.winners, "a,z");
  assert.deepEqual(tied.rows.map(row => row.score0), [-2, -3, -2, -1]);
  const manual = evaluate(policy.split("allow eligible")[0], data);
  assert.equal(manual.winners, "");
  assert.deepEqual(manual.rows.map(r => r.status),
    ["needs_approval", "needs_approval", "needs_approval", "rejected"]);

  for (const bad of [
    quotes.replace('"insured": false', '"insured": 0'),
    quotes.replace('"insured": false', '"insured": false, "insured": true'),
    quotes.replace('"insured": false', '"insured": false, "extra": 2'),
    quotes.replace('"insured": false,', ""),
    quotes.replace("450", "9223372036854775808"),
  ]) {
    assert.notEqual(bad, quotes);
    assert.equal(generate(shipping, bad, 2), "");
  }

  // A rejected, unselected option overflows after an allowed candidate.
  // Exercise release arithmetic on both targets with the exact signed maximum.
  for (const flags of [[], ["--sweep", "small", "cost", "2"]]) {
    evaluate(`policy Overflow
purpose "Keep small totals."
option cost: int
require small: option.cost < 50
allow routine: True
prefer total: minimize option.cost + 1`,
    '{"facts":{},"options":{"small":{"cost":1},"skip":{"cost":9223372036854775807}}}', "overflow", flags);
  }
  console.log("Shipping, credit, ties, approval, escaped text, invalid data and overflow checks passed.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
