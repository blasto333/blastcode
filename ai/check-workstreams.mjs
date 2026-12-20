// Integration only. Run reviewed code in a disposable, credentials-free checkout.
// Neither an AI proposal nor any JSON file gets to specify a command to run.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const work = mkdtempSync(join(tmpdir(), "blasto-streams-"));
const read = path => JSON.parse(readFileSync(join(root, path), "utf8"));
function save(name, value) {
  const path = join(work, name);
  writeFileSync(path, JSON.stringify(value), { flag: "wx" });
  return path;
}
function run(status, ...args) {
  const r = spawnSync(process.execPath, args, { cwd: root, timeout: 300000, encoding: "utf8" });
  if (r.error) throw r.error;
  assert.equal(r.status, status, args[0] + " failed. Check that all three projects are present.\n" + r.stderr);
  return JSON.parse(r.stdout);
}

// These are the exact inputs exercised by the two fixed runners below.
// Matching answer IDs alone could hide an edit to an example's inputs.
const exercised = {
  room: { start: { guests: 0 }, two: { guests: 2 } },
  shop: { discount: { cents: 500, pct: 20 }, empty: { cents: 0, pct: 20 } },
};

try {
  for (const [name, script, aiPrefix, fixturePrefix] of [
    ["room", "examples/check-in/check.mjs", "room-", "room-"],
    ["shop", "tests/contract/check.mjs", "", ""],
  ]) {
    const spec = "spec/" + name + ".json";
    const context = "ai/" + aiPrefix + "context.json";
    const { examples, ...brief } = read(spec);
    assert.deepEqual(Object.fromEntries(examples.map(({id, inputs}) => [id, inputs])),
      exercised[name], "The runner must exercise the exact inputs saved in the spec");
    assert.deepEqual(read(context), brief, "AI needs the same bounds and revision, without the answers");
    const results = run(0, script);
    assert.deepEqual(results, read("spec/" + fixturePrefix + "results.json"));
    const report = save(name + "-results.json", results);
    assert.deepEqual(run(0, "spec/check.mjs", spec, "--results", report),
      { state: "examples-match", examples: examples.length });
    const proposal = run(0, "ai/propose.mjs", context, "--reply", "ai/" + aiPrefix + "reply.json");
    assert.deepEqual(proposal, read("spec/" + fixturePrefix + "proposal.json"));
    const draft = save(name + "-proposal.json", proposal);
    const review = run(3, "spec/check.mjs", spec, "--proposal", draft);
    assert.equal(review.state, "review-needed");
    assert.equal(review.scenario, "full");
    assert.equal(run(1, "spec/check.mjs", spec, "--results", draft).state, "invalid");
    // Even if both known cases pass, changing a bound requires a decision.
    const changed = read(spec);
    changed.inputs[name === "room" ? "guests" : "pct"].max--;
    const edit = save(name + "-changed.json", changed);
    assert.equal(run(3, "spec/check.mjs", edit, "--against", spec, "--results", report).state, "review-needed");
    console.log(brief.operation + " matched. The new question and the narrower limit both need review.");
  }
} finally {
  rmSync(work, { recursive: true, force: true });
}
