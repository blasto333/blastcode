// Integration only. Run reviewed code in a disposable, credentials-free checkout.
// Neither an AI proposal nor any JSON file gets to specify a command to run.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { compile } from "../tests/contract/targets.mjs";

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

// Pin the target here, independently of the returned report. This plan is
// for the runner only. Neither the cases nor the report enter the AI prompt.
function measure(spec) {
  const { operation, revision, inputs, output, examples } = read(spec);
  const plan = run(0, "spec/check.mjs", spec, "--plan");
  assert.deepEqual(plan, {
    version: 2, operation, revision, inputs, output,
    cases: examples.map(({ id, inputs }) => ({ id, inputs })),
  });
  const report = JSON.parse(execFileSync("python3", ["-I", "spec/measure.py"], {
    cwd: root, input: JSON.stringify(plan), encoding: "utf8", timeout: 10000,
  }));
  const file = save(operation + "-python.json", report);
  assert.deepEqual(run(0, "spec/check.mjs", spec, "--results", file, "--target", "python"),
    { state: "examples-match", target: "python", examples: examples.length });
  assert.equal(run(1, "spec/check.mjs", spec, "--results", file, "--target", "blasto-native").state, "invalid");
  return { file, cases: plan.cases, results: report.results };
}

function rejectStale(spec, changed, report) {
  const edit = save(changed.operation + "-stale.json", changed);
  assert.deepEqual(run(3, "spec/check.mjs", edit, "--against", spec, "--plan"), { state: "review-needed" });
  assert.equal(run(1, "spec/check.mjs", edit, "--results", report, "--target", "python").state, "invalid");
}

// A fixed negative control, never a suggested edit. Keep the tests and Spec
// intact. The mistaken calculation counts pairs instead of people.
function checkWrongCount(spec) {
  const source = readFileSync(join(root, "examples/check-in/room.blasto"), "utf8");
  const parts = source.split("return 5 - guests;");
  assert.equal(parts.length, 2, "Review the class calculation before changing the negative control");
  const path = join(work, "pairs.blasto");
  writeFileSync(path, parts.join("return 5 - guests / 2;"), { flag: "wx" });
  const commands = compile(path, work);
  assert.equal(commands.length, 2, "Expect native and WASI");
  for (const [i, [bin, ...args]] of commands.entries()) {
    const results = Object.entries(exercised.room).map(([id, { guests }]) => {
      const value = execFileSync(bin, [...args, String(guests)], { encoding: "utf8", timeout: 10000 });
      assert.match(value, /^\d+\r?\n$/);
      return { id, actual: Number(value) };
    });
    const wrong = save("pairs-" + i + ".json", { version: 1, operation: "room.seats.v1", revision: 1, results });
    assert.deepEqual(run(4, "spec/check.mjs", spec, "--results", wrong), { state: "mismatch", failed: ["two"] });
  }
  console.log("Counting pairs failed the two-arrival case on native and WASI.");
}

try {
  for (const [name, script, aiPrefix, fixturePrefix] of [
    ["room", "examples/check-in/check.mjs", "room-", "room-"],
    ["shop", "tests/contract/check.mjs", "", ""],
  ]) {
    const spec = "spec/" + name + ".json";
    const context = "ai/" + aiPrefix + "context.json";
    const local = "ai/" + aiPrefix + "review.json";
    const reply = "ai/" + aiPrefix + "reply.json";
    const python = measure(spec);
    const { examples, ...brief } = read(spec);
    assert.deepEqual(Object.fromEntries(python.cases.map(({ id, inputs }) => [id, inputs])),
      exercised[name], "The runner must exercise the exact inputs saved in the spec");
    assert.deepEqual(read(context), brief, "AI needs the same bounds and revision, without the answers");
    const { version, operation, revision } = brief;
    const localReview = read(local);
    const byId = (a, b) => a.id.localeCompare(b.id);
    assert.deepEqual({ ...localReview, covered: localReview.covered.toSorted(byId) }, {
      version, operation, revision,
      covered: python.cases.toSorted(byId),
      deferred: [],
    }, "Review only the known case IDs and inputs, without rules or answers");
    if (name === "room") {
      const stale = read(spec);
      stale.examples.find(row => row.id === "two").inputs.guests = 3;
      rejectStale(spec, stale, python.file);
      checkWrongCount(spec);
    }
    const results = run(0, script);
    assert.deepEqual(results, read("spec/" + fixturePrefix + "results.json"));
    const answers = rows => Object.fromEntries(rows.map(({ id, actual }) => [id, actual]));
    assert.deepEqual(answers(results.results), answers(python.results));
    const report = save(name + "-results.json", results);
    assert.deepEqual(run(0, "spec/check.mjs", spec, "--results", report),
      { state: "examples-match", examples: examples.length });
    const selected = run(0, "ai/propose.mjs", context, "--review", local, reply);
    assert.deepEqual(selected, [read("spec/" + fixturePrefix + "proposal.json")]);
    const [proposal] = selected;
    const deferred = save(name + "-later.json", { ...read(local), deferred: [proposal.inputs] });
    assert.deepEqual(run(0, "ai/propose.mjs", context, "--review", deferred, reply), []);
    const draft = save(name + "-proposal.json", proposal);
    const review = run(3, "spec/check.mjs", spec, "--proposal", draft);
    assert.equal(review.state, "review-needed");
    assert.equal(review.scenario, "full");
    assert.equal(run(1, "spec/check.mjs", spec, "--results", draft).state, "invalid");
    for (const [i, change] of [
      { scenario: examples[0].id }, { inputs: examples[0].inputs }, { revision: revision + 1 },
    ].entries()) {
      const invalid = save(name + "-invalid-" + i + ".json", { ...proposal, ...change });
      assert.equal(run(1, "spec/check.mjs", spec, "--proposal", invalid).state, "invalid");
    }
    // Even if both known cases pass, changing a bound requires a decision.
    const changed = read(spec);
    changed.inputs[name === "room" ? "guests" : "pct"].max--;
    const edit = save(name + "-changed.json", changed);
    assert.equal(run(3, "spec/check.mjs", edit, "--against", spec, "--results", report).state, "review-needed");
    assert.equal(run(1, "spec/check.mjs", edit, "--results", python.file, "--target", "python").state, "invalid");
    console.log(brief.operation + " matched. The new question and the narrower limit both need review.");
  }
  const cart = read("spec/cart.json");
  const measured = measure("spec/cart.json");
  cart.inputs.price.unit = "dollars";
  rejectStale("spec/cart.json", cart, measured.file);
  console.log("Python measurements matched. Changed inputs, limits, units and wrong targets were rejected.");
} finally {
  rmSync(work, { recursive: true, force: true });
}
