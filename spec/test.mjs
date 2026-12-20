import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import "./changes.test.mjs";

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

  assert.deepEqual(read("room.json"), room);
});

test("a matching revision 2 measurement cannot approve the new one-guest rule", () => {
  const candidate = "room-candidate.json";
  const against = ["--against", "room.json"];
  const plan = run(0, candidate, "--plan");
  assert.equal(plan.revision, 2);
  const report = write(measure(plan), "candidate-results.json");
  const args = ["--results", report, ...target];
  assert.deepEqual(run(0, candidate, ...args), { state: "examples-match", target: "python", examples: 3 });
  assert.deepEqual(run(3, candidate, ...against, ...args), {
    state: "review-needed", changes: ["Changed revision from 1 to 2.", "Added one (guests=1 → 4)."],
  });
  assert.deepEqual(run(3, candidate, ...against, "--plan"), { state: "review-needed" });
  run(1, "room.json", ...args);
  run(1, candidate, "--results", "room-results-v2.json", ...target);
  run(1, candidate, "--proposal", "room-proposal.json");

  const fresh = { ...read("room-proposal.json"), revision: 2 };
  assert.equal(run(3, candidate, "--proposal", write(fresh)).scenario, "full");
  run(1, candidate, "--proposal", write({ ...fresh, scenario: "first", inputs: { guests: 1 } }));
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

function measure(plan, status = 0, ...args) {
  const result = spawnSync("python3", ["-I", "measure.py", ...args], {
    cwd: here, encoding: "utf8", timeout: 5000,
    input: typeof plan === "string" ? plan : JSON.stringify(plan),
  });
  if (result.error) throw result.error;
  assert.equal(result.status, status, result.stderr + result.stdout);
  if (status) assert.equal(result.stdout, "");
  else return JSON.parse(result.stdout);
}

const target = ["--target", "python"];
const measured = read("room-results-v2.json");

test("an independent program can measure version 2 plans without receiving answers or prose", () => {
  for (const file of ["room.json", "shop.json", "cart.json"]) {
    const { operation, revision, inputs, output, examples } = read(file);
    const plan = run(0, file, "--plan");
    assert.deepEqual(plan, {
      version: 2, operation, revision, inputs, output,
      cases: examples.map(({ id, inputs }) => ({ id, inputs })),
    });
    const report = measure(plan);
    if (file === "room.json") assert.deepEqual(report, measured);
    assert.deepEqual(run(0, file, ...target, "--results", write(report)),
      { state: "examples-match", target: "python", examples: examples.length });
  }
});

test("a changed count with the same ID and answer invalidates the old measurement", () => {
  const room = read("room.json");
  room.examples[1].inputs.guests = 3;
  const file = write(room, "changed.json");
  const args = [file, "--results", "room-results-v2.json", ...target];
  assert.equal(run(1, ...args).message,
    "Different inputs for example two. Report used guests=2, spec requires guests=3.");
  assert.deepEqual(run(3, ...args, "--against", "room.json").changes,
    ["Changed example two from (guests=2 → 3) to (guests=3 → 3)."]);
  // A new measurement for 3 guests is valid evidence, but disagrees with 3 seats.
  const fresh = measure(run(0, file, "--plan"));
  assert.deepEqual(run(4, file, "--results", write(fresh), ...target),
    { state: "mismatch", target: "python", failed: ["two"] });
});

test("swapping cart arguments keeps the total but exposes both stale inputs", () => {
  const report = measure(run(0, "cart.json", "--plan"));
  const row = report.results.find(result => result.id === "three");
  assert.equal(row.actual, 15);
  row.inputs = { quantity: 5, price: 3 };
  const check = () => run(1, "cart.json", "--results", write(report), ...target);
  assert.equal(check().message, "Different inputs for example three. " +
    "Report used price=3, spec requires price=5. Report used quantity=5, spec requires quantity=3.");
  row.inputs.price = "untrusted text";
  assert.doesNotMatch(check().message, /untrusted text/);
});

test("pin the target and require the complete interface and exact arguments", () => {
  const [start, two] = measured.results;
  const args = ["room.json", ...target, "--results"];
  for (const change of [
    { version: 1 }, { operation: "other" }, { revision: 2 }, { target: "native" }, { target: undefined },
    { inputs: { guests: { min: 0, max: 4 } } }, { output: { min: 0, max: 6 } },
    { results: [two, two] }, { results: [start] }, { results: [start, { ...two, inputs: { count: 2 } }] },
    { results: [start, { ...two, inputs: { guests: 2, extra: 0 } }] },
    { results: [start, { ...two, inputs: undefined }] }, { results: [start, { ...two, actual: 6 }] },
    { results: [start, { ...two, expected: 3 }] }, { command: "invalid" },
  ]) run(1, ...args, write({ ...measured, ...change }));
  run(1, ...args, "room-results.json");
  run(1, "room.json", "--results", "room-results-v2.json");
  run(1, ...args, "room-results-v2.json", ...target);
  run(1, ...args, "room-results-v2.json", "--plan");
  run(1, "room.json", ...target);
  run(1, "room.json", "--plan", "--proposal", "room-proposal.json");
  run(1, "room.json", "--plan", "--plan");
});

test("a missing price cannot stand in for a known zero", () => {
  const report = measure(run(0, "cart.json", "--plan"));
  const free = report.results.find(row => row.id === "free");
  assert.equal(free.actual, 0);
  for (const actual of [null, undefined]) {
    free.actual = actual;
    run(1, "cart.json", "--results", write(report), ...target);
  }
});

test("unit changes need review even when the same numbers come back in a different order", () => {
  const cart = read("cart.json");
  const report = measure(run(0, "cart.json", "--plan"));
  report.results.reverse();
  report.results[0].inputs = { quantity: 3, price: 0 };
  report.inputs = { quantity: report.inputs.quantity, price: report.inputs.price };
  const args = ["--results", write(report, "cart-results.json"), ...target];
  run(0, "cart.json", ...args);
  run(1, "cart.json", "--results", write({
    ...report, version: 1, target: undefined, inputs: undefined, output: undefined,
    results: report.results.map(({ id, actual }) => ({ id, actual })),
  }));
  for (const unit of [undefined, "", "two words", 1, ["cents"]]) {
    cart.output.unit = unit;
    run(1, write(cart));
  }
  cart.output.unit = "dollars";
  cart.inputs.price.unit = "dollars";
  const candidate = write(cart);
  run(1, candidate, ...args);
  const review = run(3, candidate, "--against", "cart.json", ...args);
  assert.deepEqual(review.changes, [
    "Changed input price from 0 through 65535 cents to 0 through 65535 dollars.",
    "Changed output from 0 through 4294967295 cents to 0 through 4294967295 dollars.",
  ]);
});

test("a baseline conflict exposes no answers in plans or drafts and never edits files", () => {
  const room = read("room.json");
  room.examples[1].expected = 4;
  const candidate = write(room, "candidate.json");
  const baseline = write(read("room.json"), "baseline.json");
  const draft = write(read("room-proposal.json"), "draft.json");
  const broken = write("{", "broken.json");
  const files = [candidate, baseline, draft, broken];
  const snapshot = () => files.map(file => readFileSync(file, "utf8"));
  const before = snapshot();
  const args = [candidate, "--against", baseline];
  assert.deepEqual(run(3, ...args, "--plan"), { state: "review-needed" });
  assert.deepEqual(run(3, ...args, "--proposal", draft),
    { state: "review-needed", scenario: "full", changes: ["Review the baseline changes separately."] });
  assert.deepEqual(run(3, ...args, "--results", broken, ...target).changes,
    ["Changed example two from (guests=2 → 3) to (guests=2 → 4)."]);
  run(1, candidate, "--against", broken, "--plan");
  run(1, ...args, "--proposal", broken);
  run(1, candidate, "--results", broken, ...target);
  assert.deepEqual(snapshot(), before);
});

test("the Python example fails closed on unsupported operations and malformed plans", () => {
  const plan = run(0, "room.json", "--plan");
  const [start, two] = plan.cases;
  for (const change of [
    { operation: "other" }, { expected: 3 }, { output: { min: 0, max: 6 } },
    { cases: [start, start] }, { cases: [start, { ...two, inputs: start.inputs }] },
    { cases: [{ ...two, expected: 3 }] },
    { cases: [{ ...two, inputs: { guests: 6 } }] }, { cases: [{ ...two, inputs: { guests: true } }] },
  ]) measure({ ...plan, ...change }, 1);
  for (const raw of ["2.0", "2e0", '-0,"guests":2', '1,"guests":2']) {
    measure(JSON.stringify(plan).replace('"guests":2', '"guests":' + raw), 1);
  }
});

test("catalog plans omit decisions and distinguish a free item from an unknown item", () => {
  const { operation, revision, inputs, output } = read("catalog.json");
  const plan = run(0, "catalog.json", "--plan");
  const cases = ["item-1", "item-2", "item-3"].map((id, i) => ({ id, inputs: { item: i + 1 } }));
  assert.deepEqual(plan, { version: 3, operation, revision, inputs, output, cases });
  const report = measure(plan);
  assert.deepEqual(report, read("catalog-results.json"));
  assert.deepEqual(report.results.map(row => row.actual), [500, 0, { missing: true }]);
  const check = code => run(code, "catalog.json", ...target, "--results", write(report));
  assert.deepEqual(check(0), { state: "examples-match", target: "python", examples: 3 });
  const [, free, unknown] = report.results;
  [free.actual, unknown.actual] = [unknown.actual, free.actual];
  assert.deepEqual(check(4), { state: "mismatch", target: "python", failed: ["item-2", "item-3"] });
});

test("only an explicit missing marker can represent an absent price", () => {
  const catalog = read("catalog.json");
  const report = measure(run(0, "catalog.json", "--plan"));
  for (const bad of [undefined, null, {}, { missing: false }, { missing: 1 }, { missing: true, value: 0 }]) {
    catalog.examples[2].expected = bad;
    report.results[2].actual = bad;
    run(1, write(catalog));
    run(1, "catalog.json", ...target, "--results", write(report));
  }
  catalog.output.allowMissing = false;
  catalog.examples[2].expected = { missing: true };
  run(1, write(catalog));
  catalog.examples[2].expected = 0;
  const numeric = write(catalog, "numeric.json");
  run(0, numeric);
  report.output.allowMissing = false;
  report.results[2].actual = { missing: true };
  run(1, numeric, ...target, "--results", write(report));
});

test("catalog measurements require the same version, limits and missing-value policy", () => {
  const catalog = read("catalog.json");
  const { inputs, output } = catalog;
  const plan = run(0, "catalog.json", "--plan");
  const report = measure(plan);
  for (const change of [
    { version: 2 }, { version: 4 }, { inputs: { item: { ...inputs.item, allowMissing: true } } },
    { inputs: { item: { ...inputs.item, unit: undefined } } }, { output: { ...output, unit: undefined } },
    { output: { ...output, allowMissing: undefined } }, { output: { ...output, allowMissing: 1 } },
  ]) run(1, write({ ...catalog, ...change }));
  for (const change of [
    { version: 2 }, { version: 4 }, { inputs: { item: { ...inputs.item, max: 4 } } },
    { output: { ...output, allowMissing: false } }, { output: { ...output, allowMissing: 1 } },
  ]) {
    measure({ ...plan, ...change }, 1);
    run(1, "catalog.json", ...target, "--results", write({ ...report, ...change }));
  }
  run(1, "catalog.json", "--results", write(report));
});

test("a baseline change from missing to free remains visible even with a matching report", () => {
  const candidate = read("catalog.json");
  const args = ["--against", "catalog.json"];
  candidate.examples.reverse();
  run(0, write(candidate), ...args);
  candidate.examples[0].expected = 0;
  const report = read("catalog-results.json");
  report.results[2].actual = 0;
  const check = ["--results", write(report, "fallback.json"), ...target];
  assert.deepEqual(run(4, "catalog.json", ...check).failed, ["item-3"]);
  run(0, write(candidate), ...check);
  const changes = ["Changed example item-3 from (item=3 → missing) to (item=3 → 0)."];
  assert.deepEqual(run(3, write(candidate), ...args, ...check).changes, changes);
  assert.deepEqual(run(3, write(candidate), ...args, "--plan"), { state: "review-needed" });
  candidate.output.allowMissing = false;
  assert.deepEqual(run(3, write(candidate), ...args).changes, [
    "Changed output from 0 through 4294967295 cents or missing to 0 through 4294967295 cents only.",
    ...changes,
  ]);
});

test("an explicit missing result is covered, while half-cent rounding remains open", () => {
  const { version, operation, revision } = read("catalog.json");
  const repeated = { version, operation, revision, scenario: "again", inputs: { item: 3 },
    question: "What should item 3 cost?" };
  run(1, "catalog.json", "--proposal", write(repeated));
  assert.deepEqual(run(3, "shop.json", "--proposal", "rounding-proposal.json"),
    { state: "review-needed", scenario: "rounding", changes: [] });
  run(1, "shop.json", "--results", "rounding-proposal.json");
});

test("a migration checks two independent lookups including the latest zero price", () => {
  const plan = run(0, "catalog.json", "--plan");
  const sqlite = measure(plan, 0, "--sqlite");
  const python = measure(plan);
  assert.equal(sqlite.target, "sqlite");
  assert.deepEqual(sqlite.results.map(row => row.actual), [500, 0, { missing: true }]);
  sqlite.results.reverse();
  const source = write(sqlite, "sqlite.json");
  const candidate = write(python, "python.json");
  const args = ["--compare", "sqlite", source, "python", candidate];
  assert.deepEqual(run(0, "catalog.json", ...args),
    { state: "examples-match", sourceTarget: "sqlite", candidateTarget: "python", examples: 3 });
  for (const bad of [run(0, "room.json", "--plan"), { ...plan, revision: 2 },
    { ...plan, cases: [...plan.cases, { id: "bad", inputs: { item: 4 } }] }]) {
    measure(bad, 1, "--sqlite");
  }
  measure(plan, 1, "--sqlite", "untrusted.db");

  // An earlier price, a new bug, and a mistake shared by both programs.
  sqlite.results[1].actual = 200;
  python.results[2].actual = 0;
  sqlite.results[2].actual = python.results[0].actual = 400;
  write(sqlite, "sqlite.json");
  write(python, "python.json");
  assert.deepEqual(run(4, "catalog.json", ...args).mismatches, [
    { id: "item-1", inputs: { item: 1 }, expected: 500, source: 400, candidate: 400 },
    { id: "item-2", inputs: { item: 2 }, expected: 0, source: 200, candidate: 0 },
    { id: "item-3", inputs: { item: 3 }, expected: { missing: true }, source: { missing: true }, candidate: 0 },
  ]);
});

test("both measurements must be valid before showing any migration results", () => {
  const old = structuredClone(measured);
  old.target = "legacy";
  old.results[1].actual = 4;
  const source = write(old, "legacy.json");
  const pair = ["--compare", "legacy", source, "python", "room-results-v2.json"];
  assert.deepEqual(run(4, "room.json", ...pair).mismatches, [
    { id: "two", inputs: { guests: 2 }, expected: 3, source: 4, candidate: 3 },
  ]);
  const stale = structuredClone(measured);
  stale.results[1].inputs.guests = 3;
  const invalid = run(1, "room.json", ...pair.slice(0, -1), write(stale));
  assert.deepEqual(Object.keys(invalid).sort(), ["message", "state"]);
  assert.match(invalid.message, /Different inputs/);
  for (const args of [
    pair.slice(0, -1), [...pair, "--plan"], [...pair, "--target", "python"],
    [...pair, "--results", "room-results-v2.json"], [...pair, ...pair],
    ["--compare", "python", source, "legacy", "room-results-v2.json"],
    ["--compare", "legacy", source, "legacy", source],
    ["--compare", "legacy", source, "python", "room-results.json"],
  ]) run(1, "room.json", ...args);
  assert.equal(run(3, "room-candidate.json", "--against", "room.json", ...pair).state, "review-needed");
});
