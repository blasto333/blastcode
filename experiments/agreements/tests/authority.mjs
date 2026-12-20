// Run with Node 22+ and the paths to the Blasto compiler and agreement importer.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { compare } from "./compare.mjs";
import { checkSweep } from "./independent.mjs";

const [cli, importer] = process.argv.slice(2);
assert.ok(cli && importer, "usage: authority.mjs CLI IMPORTER");
const here = path => fileURLToPath(new URL(path, import.meta.url));
const example = name => here("../examples/shipping/" + name);
const tools = [cli, importer, example("policy.agreement"), example("proposed.agreement")];
const guard = "--fail-on-expansion";
const input = example("case.json");

// Exercise the actual process exit code for an edit that leaves the winner alone.
const full = spawnSync(process.execPath, [here("./compare.mjs"), ...tools, input, guard],
  { encoding: "utf8", timeout: 360000 });
assert.equal(full.status, 6, "Expected expansion guard to stop the change");
const report = JSON.parse(full.stdout);
assert.equal(report.checked, 4);
assert.deepEqual(report.newly_allowed, ["rush"]);
assert.deepEqual(report.preferred_before, ["bike"]);
assert.deepEqual(report.preferred_after, ["bike"]);
assert.deepEqual(report.changes, [{ id: "rush", before: "needs_approval", after: "allowed" }]);

const dir = mkdtempSync(join(tmpdir(), "blasto-authority-"));
try {
  const scores = join(dir, "scores.agreement");
  writeFileSync(scores, readFileSync(tools[2], "utf8")
    .replace("minimize option.price_cents", "minimize option.price_cents + 1"));
  const scored = compare([cli, importer, tools[2], scores, input, guard]);
  assert.deepEqual(scored.summary.changes, []);
  assert.deepEqual(scored.summary.details_changed, ["bike", "van", "rush", "cheap"]);
  assert.equal(scored.exitCode, 0);
  const data = JSON.parse(readFileSync(input, "utf8"));
  delete data.options.rush;
  const smaller = join(dir, "no-rush.json");
  writeFileSync(smaller, JSON.stringify(data));
  const control = compare([...tools, smaller, guard]);
  assert.equal(control.exitCode, 0);
  assert.equal(control.summary.checked, 3);
  assert.deepEqual(control.summary.newly_allowed, []);
  assert.deepEqual(control.summary.changes, []);
  assert.deepEqual(control.summary.preferred_before, ["bike"]);
  assert.deepEqual(control.summary.preferred_after, ["bike"]);
  assert.deepEqual(control.rows, [
    ["allowed", "allowed"], ["allowed", "allowed"], ["rejected", "rejected"],
  ]);

  const sweep = compare([...tools, smaller, "--sweep", "bike", "price_cents", "1500", guard]);
  checkSweep(sweep.rows);
  assert.equal(sweep.exitCode, 6);
  assert.equal(sweep.summary.checked, 1501);
  assert.equal(sweep.summary.newly_allowed_count, 500);
  assert.equal(sweep.summary.first_newly_allowed, 1001);
  assert.equal(sweep.summary.last_newly_allowed, 1500);
  console.log("Bike stayed preferred. Removing rush hid the change. Linux and WASI matched all 1,501 price pairs.");
  console.log(JSON.stringify(sweep.summary));
} finally {
  rmSync(dir, { recursive: true, force: true });
}
