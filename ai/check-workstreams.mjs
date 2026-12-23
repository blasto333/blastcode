// Integration only. Run reviewed code in a disposable, credentials-free checkout.
// Neither an AI proposal nor any JSON file gets to specify a command to run.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { checkRiders } from "../spec/check-riders.mjs";
import { riderReports } from "../spec/website/test-tour.mjs";
import { compile } from "../tests/contract/targets.mjs";
import { checkCatalog } from "./check-catalog.mjs";
import { checkFocus } from "./check-focus.mjs";
import { checkRegeneration } from "./check-regeneration.mjs";
import { checkShop } from "./check-shop.mjs";
import { checkTour } from "./test-tour.mjs";
import { checkVibe } from "./test-vibe.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const work = mkdtempSync(join(tmpdir(), "blasto-streams-"));
const read = path => JSON.parse(readFileSync(resolve(root, path), "utf8"));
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

// The plan is for runners only. Never use these cases or reports in prompts.
function calls(spec, version = 2) {
  const { operation, revision, inputs, output, examples } = read(spec);
  const plan = run(0, "spec/check.mjs", spec, "--plan");
  assert.deepEqual(plan, {
    version, operation, revision, inputs, output,
    cases: examples.map(({ id, inputs }) => ({ id, inputs })),
  });
  return plan;
}

// Choose the app and target here, independently of the plan and returned data.
function measure(name, target, plan) {
  const [bin, ...args] = target === "python"
    ? ["python3", "-I", "spec/measure.py"]
    : [process.execPath, "tests/contract/measure.mjs", name, target];
  return JSON.parse(execFileSync(bin, args, {
    cwd: root, input: JSON.stringify(plan), encoding: "utf8", timeout: 180000,
  }));
}

function verifyTargets(name, spec, plan) {
  const targets = ["python", "blasto-native", "blasto-wasi", "blasto-worker"];
  if (name !== "cart") targets.push("blasto-browser"); // The cart has no browser export.
  const reports = new Map();
  for (const target of targets) {
    const report = measure(name, target, plan);
    const file = save(name + "-" + target + ".json", report);
    assert.deepEqual(run(0, "spec/check.mjs", spec, "--results", file, "--target", target),
      { state: "examples-match", target, examples: plan.cases.length });
    const other = target === "python" ? "blasto-native" : "python";
    assert.equal(run(1, "spec/check.mjs", spec, "--results", file, "--target", other).state, "invalid");
    reports.set(target, file);
  }
  console.log(name + " matched on " + targets.join(", ") + ".");
  return reports;
}

function rejectStale(spec, edit, reports) {
  assert.deepEqual(run(3, "spec/check.mjs", edit, "--against", spec, "--plan"), { state: "review-needed" });
  for (const [target, file] of reports) {
    assert.equal(run(1, "spec/check.mjs", edit, "--results", file, "--target", target).state, "invalid");
  }
}

function rejectWithoutOutput(args, input = "") {
  const result = spawnSync(process.execPath, args, { cwd: root, input, timeout: 10000, encoding: "utf8" });
  assert.equal(result.status, 1);
  assert.equal(result.stdout, "");
}

// Compare independently written examples by ID, inputs and required number.
// The generated sentence is a draft. Prior rules must survive byte for byte.
function checkOwnerDraft() {
  const base = "spec/room.blastospec";
  const define = ["ai/define.mjs", "ai/room-context.json"];
  const original = read(base);
  const cases = spec => spec.examples.map(({ id, inputs, expected }) => ({ id, inputs, expected }));
  const initial = run(0, ...define, "ai/room-decisions.json");
  assert.deepEqual(cases(initial), cases(original));
  const created = save("new-class.json", initial);
  assert.deepEqual(calls(created), calls(base));

  const extend = [...define, "ai/room-addition.json", "--extend"];
  const candidate = run(0, ...extend, base);
  assert.deepEqual(candidate.examples.slice(0, original.examples.length), original.examples);
  assert.deepEqual(cases(candidate), cases(read("spec/room-candidate.json")));
  assert.deepEqual(read(base), original);
  const path = save("proposed-class.json", candidate);
  assert.deepEqual(calls(path), calls("spec/room-candidate.json"));
  rejectWithoutOutput([...extend, path]); // old revision
  rejectWithoutOutput([...extend, save("wrong-purpose.json", { ...original, purpose: "Different job" })]);
  rejectWithoutOutput([...extend, save("bad-example.json", { ...original, examples: [{ id: "invalid" }] })]);
  const owner = read("ai/room-addition.json");
  for (const fields of [{ guests: 2 }, { id: "two" }]) {
    const file = save("duplicate-" + Object.keys(fields)[0], {
      ...owner, decisions: [{ ...owner.decisions[0], ...fields }],
    });
    rejectWithoutOutput([...define, file, "--extend", base]);
  }
  return path;
}

// A short decision sheet can expand past the context limit when formatted.
function checkShopDraft() {
  const define = ["ai/define.mjs", "ai/context.json"];
  const item = cents => ({ id: "order-" + cents, cents, pct: 0, totalCents: cents });
  const owner = { version: 1, operation: "shop.price.v1", baseRevision: 0,
    decisions: Array.from({ length: 50 }, (_, i) => item(i + 1)) };
  const original = run(0, ...define, save("orders.json", owner));
  const text = JSON.stringify(original, null, 2) + "\n";
  assert.ok(Buffer.byteLength(text) > 8192);
  const path = join(work, "prices.json");
  writeFileSync(path, text);
  const more = save("more.json", { ...owner, baseRevision: 1, decisions: [item(51)] });
  const extend = [...define, more, "--extend", path];
  const next = run(0, ...extend);
  assert.deepEqual(next.examples.slice(0, 50), original.examples);
  assert.equal(next.examples.length, 51);
  writeFileSync(path, text.padEnd(65537));
  rejectWithoutOutput(extend);

  const [rounding] = run(0, "ai/propose.mjs", "ai/context.json", "--review", "ai/review.json", "ai/rounding-reply.json");
  assert.deepEqual(rounding, read("spec/rounding-proposal.json"));
  assert.equal(run(3, "spec/check.mjs", "spec/shop.blastospec", "--proposal", save("rounding.json", rounding)).state,
    "review-needed");
}

// Exercise a separate, unapproved revision in temporary files. Only a human
// can decide to replace the baseline. Never relabel an old reply or result.
function checkCandidate() {
  const spec = checkOwnerDraft();
  assert.deepEqual(run(3, "spec/check.mjs", spec, "--against", "spec/room.blastospec", "--plan"),
    { state: "review-needed" });
  const plan = calls(spec);
  const context = { ...read("ai/room-context.json"), revision: 2 };
  const { examples, ...brief } = read(spec);
  assert.ok(isDeepStrictEqual(brief, context), "Review the candidate context locally.");
  assert.deepEqual(examples.find(row => row.id === "one")?.inputs, { guests: 1 });
  const file = save("candidate-context.json", context);
  const header = { version: 1, operation: "room.seats.v1", revision: 2 };
  const local = save("candidate-review.json", { ...header, covered: plan.cases, deferred: [] });
  const review = ["ai/propose.mjs", file, "--review", local];
  const first = save("first.json", { ...header, scenario: "first", inputs: { guests: 1 } });
  const full = save("full.json", { ...header, scenario: "full", inputs: { guests: 5 } });
  assert.deepEqual(run(0, ...review, first), []);
  const repeat = save("repeat.json", run(0, "ai/propose.mjs", file, "--reply", first));
  assert.equal(run(1, "spec/check.mjs", spec, "--proposal", repeat).state, "invalid");
  const selected = run(0, ...review, first, full);
  assert.deepEqual(selected, [{ ...read("spec/room-proposal.json"), revision: 2 }]);
  // An isolated measurement of the unapproved candidate can only help review.
  const measured = save("candidate-python.json", measure("room", "python", plan));
  assert.deepEqual(run(0, "ai/inspect.mjs", spec, "--target", "python", measured, "--review", local, first, full).questions,
    selected);
  assert.equal(run(3, "spec/check.mjs", spec, "--against", "spec/room.blastospec",
    "--results", measured, "--target", "python").state, "review-needed");
  const draft = save("candidate-question.json", selected[0]);
  assert.equal(run(3, "spec/check.mjs", spec, "--proposal", draft).scenario, "full");

  // A stale reply or unsupported decision revision must leave no output.
  rejectWithoutOutput([...review, "ai/room-reply.json"]);
  rejectWithoutOutput(["tests/contract/measure.mjs", "room", "blasto-native"], JSON.stringify(plan));
  console.log("Revision 2 still needs review. The full class question remains open.");
}

// A fixed negative control, never a suggested edit. Keep the tests and Spec
// intact. The mistaken calculation counts pairs instead of people.
function checkWrongCount(spec, reports) {
  const source = readFileSync(join(root, "examples/check-in/room.blasto"), "utf8");
  const parts = source.split("return 5 - guests;");
  assert.equal(parts.length, 2, "Review the class calculation before changing the negative control");
  const path = join(work, "pairs.blasto");
  writeFileSync(path, parts.join("return 5 - guests / 2;"), { flag: "wx" });
  const commands = compile(path, work);
  assert.equal(commands.length, 2, "Expect native and WASI");
  const targets = new Set(["blasto-native", "blasto-wasi"]);
  for (const [i, [bin, ...args]] of commands.entries()) {
    const target = bin === process.execPath ? "blasto-wasi" : "blasto-native";
    assert.ok(targets.delete(target));
    const results = Object.entries(exercised.room).map(([id, { guests }]) => {
      const value = execFileSync(bin, [...args, String(guests)], { encoding: "utf8", timeout: 10000 });
      assert.match(value, /^(0|[1-9]\d*)\r?\n$/);
      return { id, inputs: { guests }, actual: Number(value) };
    });
    const bounds = { min: 0, max: 5 };
    const wrong = save("pairs-" + i + ".json", {
      version: 2, operation: "room.seats.v1", revision: 1, inputs: { guests: bounds }, output: bounds, target, results,
    });
    assert.deepEqual(run(4, "spec/check.mjs", spec, "--results", wrong, "--target", target),
      { state: "mismatch", target, failed: ["two"] });
    const view = run(4, "ai/inspect.mjs", spec, "--target", target, wrong,
      "--review", "ai/room-review.json", "ai/room-reply.json");
    assert.deepEqual(view.questions, []);
    assert.ok(view.observations.some(line => /2 arrivals.*4 seats left.*Mismatch/.test(line)));
    const explain = ["ai/explain.mjs", spec, "--target", target];
    const correct = reports.get(target);
    const summary = execFileSync(process.execPath, [...explain, wrong, correct],
      { cwd: root, encoding: "utf8", timeout: 15000 });
    assert.match(summary, /After 0 arrivals, .*Both match\./);
    assert.match(summary, /After 2 arrivals, the rule calls for 3 seats left\. First report showed 4 seats left\. Second report showed 3 seats left\. Now matches\./);
    console.log("Temporary pair counter first, original class app second.\n" + summary.trim());
    const reverse = spawnSync(process.execPath, [...explain, correct, wrong], { cwd: root, encoding: "utf8", timeout: 15000 });
    assert.equal(reverse.status, 4);
    assert.match(reverse.stdout, /After 2 arrivals, .*New mismatch\./);
  }
  console.log("Counting pairs failed the two-arrival case on native and WASI.");
}

// Use the compiled programs' measurements, never a saved answer or AI reply.
function checkTourBuilds() {
  const native = riderReports["blasto-native"];
  const wasi = riderReports["blasto-wasi"];
  const { code, summary } = checkRiders(native, wasi);
  assert.equal(code, 0);
  assert.deepEqual(summary.checks.map(row => [row.target, row.passed.length]),
    [["python", 3], ["blasto-native", 3], ["blasto-wasi", 3]]);

  // Simulate reserving a seat for the guide who meets the group at the museum.
  const copy = JSON.parse(wasi);
  copy.results.find(row => row.id === "one-guide-riding").actual = 6;
  const changed = checkRiders(native, JSON.stringify(copy));
  assert.equal(changed.code, 4);
  assert.deepEqual(changed.summary.checks.map(row => row.failed), [[], [], ["one-guide-riding"]]);
  // Even a correct four-seat answer needs evidence that no guide rides back.
  const incomplete = JSON.parse(native);
  delete incomplete.results.find(row => row.id === "no-guides-riding").inputs.riding;
  const missing = checkRiders(JSON.stringify(incomplete), wasi);
  assert.equal(missing.code, 1);
  const [python, invalid, complete] = missing.summary.checks;
  assert.deepEqual(python, summary.checks[0]);
  assert.deepEqual(complete, summary.checks[2]);
  assert.equal(invalid.report, "invalid");
  assert.deepEqual(invalid.skipped, summary.checks[1].passed);
  assert.deepEqual(invalid.passed, []);
  assert.deepEqual(invalid.failed, []);
  console.log("All three tour builds matched. Only the changed WASI copy counted an extra seat.");
  console.log("A missing guide count invalidated only the incomplete native copy.");
}

try {
  checkFocus();
  checkTour();
  checkTourBuilds();
  checkVibe();
  checkRegeneration();
  for (const [name, script, aiPrefix, fixturePrefix] of [
    ["room", "examples/check-in/check.mjs", "room-", "room-"],
    ["shop", "tests/contract/check.mjs", "", ""],
  ]) {
    const spec = "spec/" + name + ".blastospec";
    const context = "ai/" + aiPrefix + "context.json";
    const local = "ai/" + aiPrefix + "review.json";
    const reply = "ai/" + aiPrefix + "reply.json";
    const plan = calls(spec);
    const { examples, ...brief } = read(spec);
    assert.deepEqual(Object.fromEntries(plan.cases.map(({ id, inputs }) => [id, inputs])),
      exercised[name], "The runner must exercise the exact inputs saved in the spec");
    // A mismatched purpose could contain private text. Never print the diff.
    assert.ok(isDeepStrictEqual(read(context), brief), "Review the operation, purpose, bounds and revision locally.");
    const { version, operation, revision } = brief;
    const localReview = read(local);
    const byId = (a, b) => a.id.localeCompare(b.id);
    assert.deepEqual({ ...localReview, covered: localReview.covered.toSorted(byId) }, {
      version, operation, revision,
      covered: plan.cases.toSorted(byId),
      deferred: [],
    }, "Review only the known case IDs and inputs, without rules or answers");
    const reports = verifyTargets(name, spec, plan);
    if (name === "room") {
      const stale = read(spec);
      stale.examples.find(row => row.id === "two").inputs.guests = 3;
      const edit = save("three-guests.json", stale);
      rejectStale(spec, edit, reports);
      // In this synthetic copy, a fresh run for three guests now disagrees
      // with the unchanged answer. The trusted two-guest case stays intact.
      const fresh = save("fresh.json", measure(name, "blasto-native", calls(edit)));
      assert.deepEqual(run(4, "spec/check.mjs", edit, "--results", fresh, "--target", "blasto-native"),
        { state: "mismatch", target: "blasto-native", failed: ["two"] });
      checkWrongCount(spec, reports);
    }
    // Keep the original version 1 comparison while both runners are under review.
    const results = run(0, script);
    assert.deepEqual(results, read("spec/" + fixturePrefix + "results.json"));
    const report = save(name + "-results.json", results);
    assert.deepEqual(run(0, "spec/check.mjs", spec, "--results", report),
      { state: "examples-match", examples: examples.length });
    const selected = run(0, "ai/propose.mjs", context, "--review", local, reply);
    assert.deepEqual(selected, [read("spec/" + fixturePrefix + "proposal.json")]);
    for (const [target, file] of reports) {
      const result = run(0, "ai/inspect.mjs", spec, "--target", target, file, "--review", local, reply);
      assert.equal(result.state, "examples-match");
      assert.equal(result.observations.length, examples.length);
      assert.deepEqual(result.questions, selected);
    }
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
    rejectStale(spec, edit, reports);
    console.log(brief.operation + " matched. The new question and the narrower limit both need review.");
  }
  const cart = read("spec/cart.blastospec");
  const reports = verifyTargets("cart", "spec/cart.blastospec", calls("spec/cart.blastospec"));
  cart.inputs.price.unit = "dollars";
  rejectStale("spec/cart.blastospec", save("changed-unit.json", cart), reports);
  console.log("Changed inputs, limits, units and wrong targets were rejected.");
  checkCandidate();
  checkShopDraft();
  checkShop();
  const catalog = "spec/catalog.blastospec";
  const plan = calls(catalog, 3);
  checkCatalog(plan, verifyTargets("catalog", catalog, plan));
} finally {
  rmSync(work, { recursive: true, force: true });
}
