import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import "./changes.test.mjs";

// Register every test before yielding to the runner. With a name filter, a
// top-level await can let the root cleanup remove fixtures between tests.
if (process.env.BLASTO_SPEC_TEST_CLI) createRequire(import.meta.url)("./website.test.mjs");

const here = fileURLToPath(new URL("./", import.meta.url));
const tmp = mkdtempSync(join(tmpdir(), "spec check-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
const spec = read("shop.blastospec");
const report = read("results.json");
const proposal = read("proposal.json");

function read(name) {
  return JSON.parse(readFileSync(resolve(here, name), "utf8"));
}

function write(data, name = "input.json") {
  const file = join(tmp, name);
  writeFileSync(file, typeof data === "string" ? data : JSON.stringify(data));
  return file;
}

function runCLI(code, ...args) {
  const native = spawnSync(resolve(process.env.BLASTO_SPEC_TEST_CLI), ["spec", "check", ...args],
    { cwd: here, encoding: "utf8", timeout: 5000 });
  if (native.error) throw native.error;
  assert.equal(native.status, code, native.stderr + native.stdout);
  return native;
}

function run(code, ...args) {
  const result = spawnSync(process.execPath, ["check.mjs", ...args], { cwd: here, encoding: "utf8", timeout: 5000 });
  if (result.error) throw result.error;
  assert.equal(result.status, code, result.stderr + result.stdout);
  const reply = JSON.parse(result.stdout);
  if (code === 1) assert.equal(reply.state, "invalid");
  if (args.includes("--also") || args.includes("--target")) assert.equal(result.stderr, "");
  // CI exercises the compiled command on the same cases, including invalid
  // files, changed baselines and wrong reports. This suite also runs alone.
  if (process.env.BLASTO_SPEC_TEST_CLI) {
    const native = runCLI(code, ...args);
    const checked = JSON.parse(native.stdout);
    if (code === 1 && !reply.checks) {
      assert.equal(checked.state, "invalid");
      assert.equal(checked.checks, undefined);
    } else assert.deepEqual(checked, reply);
    assert.equal(native.stderr, result.stderr);
    return checked;
  }
  return reply;
}

test("the full class stays an open question until a person records a new example", () => {
  const room = read("room.blastospec");
  const draft = read("room-proposal.json");
  assert.deepEqual(run(0, "room.blastospec", "--results", "room-results.json"),
    { state: "examples-match", examples: 2 });
  assert.deepEqual(run(3, "room.blastospec", "--proposal", "room-proposal.json"),
    { state: "review-needed", scenario: "full", changes: [] });
  run(1, "room-proposal.json");
  run(1, "room.blastospec", "--results", "room-proposal.json");
  run(1, "room.blastospec", "--proposal", write({ ...draft, expected: 0 }));
  run(1, "room.blastospec", "--proposal", write({ ...draft, approved: true }));
  run(1, write({ ...room, examples: [...room.examples, draft] }));

  assert.deepEqual(read("room.blastospec"), room);
});

test("a matching revision 2 measurement cannot approve the new one-guest rule", () => {
  const candidate = "room-candidate.json";
  const against = ["--against", "room.blastospec"];
  const plan = run(0, candidate, "--plan");
  assert.equal(plan.revision, 2);
  const report = write(measure(plan), "candidate-results.json");
  const args = ["--results", report, ...target];
  assert.deepEqual(run(0, candidate, ...args), { state: "examples-match", target: "python", examples: 3 });
  assert.deepEqual(run(3, candidate, ...against, ...args), {
    state: "review-needed", changes: ["Changed revision from 1 to 2.", "Added one (guests=1 → 4)."],
  });
  assert.deepEqual(run(3, candidate, ...against, "--plan"), { state: "review-needed" });
  run(1, "room.blastospec", ...args);
  run(1, candidate, "--results", "room-results-v2.json", ...target);
  run(1, candidate, "--proposal", "room-proposal.json");

  const fresh = { ...read("room-proposal.json"), revision: 2 };
  assert.equal(run(3, candidate, "--proposal", write(fresh)).scenario, "full");
  run(1, candidate, "--proposal", write({ ...fresh, scenario: "first", inputs: { guests: 1 } }));
});

test("reject overbooking, integer overflow and stale class reports", () => {
  const room = read("room.blastospec");
  const actual = read("room-results.json");
  const draft = read("room-proposal.json");
  for (const guests of [-1, 6, 4294967296, 9007199254740992]) {
    run(1, "room.blastospec", "--proposal", write({ ...draft, inputs: { guests } }));
    run(1, write({ ...room, examples: [{ ...room.examples[0], inputs: { guests } }] }));
    run(1, "room.blastospec", "--results", write({ ...actual, results: [
      { id: "start", actual: guests }, actual.results[1],
    ] }));
  }
  run(1, write({ ...room, inputs: { guests: { min: 0, max: 4294967296 } } }));
  run(1, "room.blastospec", "--results", write({ ...actual, revision: 2 }));
  run(1, "room.blastospec", "--proposal", write({ ...draft, revision: 2 }));
  const wrong = { ...actual, results: [actual.results[0], { id: "two", actual: 4 }] };
  assert.deepEqual(run(4, "room.blastospec", "--results", write(wrong)), { state: "mismatch", failed: ["two"] });
});

test("validate, compare and replay without depending on report order", () => {
  assert.equal(run(0, "shop.blastospec").state, "valid");
  const reordered = { ...spec, examples: [...spec.examples].reverse() };
  assert.equal(run(0, write(reordered), "--against", "shop.blastospec").state, "valid");
  const reversed = { ...report, results: [...report.results].reverse() };
  assert.deepEqual(run(0, "shop.blastospec", "--results", write(reversed)), { state: "examples-match", examples: 2 });
  const mismatch = { ...report, results: [{ id: "discount", actual: 401 }, report.results[1]] };
  assert.deepEqual(run(4, "shop.blastospec", "--results", write(mismatch)), { state: "mismatch", failed: ["discount"] });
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
  run(1, "shop.blastospec", "--against", "shop.blastospec", "--against", "shop.blastospec");
});

test("check a trusted baseline independently of results", () => {
  run(1, "shop.blastospec", "--against", "shop.blastospec");
  const [first, second] = spec.examples;
  for (const edited of [
    { revision: 2 }, { purpose: "New purpose" }, { operation: "other" },
    { inputs: { ...spec.inputs, pct: { min: 0, max: 99 } } },
    { examples: [first] }, { examples: [{ ...first, expected: 401 }, second] },
    { examples: [{ ...first, rule: "New rule" }, second] },
    { examples: [first, second, { ...first, id: "extra", inputs: { cents: 123, pct: 50 } }] },
  ]) {
    const result = run(3, write({ ...spec, ...edited }), "--against", "shop.blastospec", "--results", "results.json");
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
  ]) run(1, "shop.blastospec", "--results", write({ ...report, ...edit }));
});

test("proposals cannot provide answers, change examples or count as results", () => {
  const draft = run(3, "shop.blastospec", "--proposal", "proposal.json");
  assert.equal(draft.state, "review-needed");
  assert.equal(draft.scenario, "full");
  for (const edit of [
    { expected: 0 }, { approved: true }, { revision: 2 }, { scenario: "empty" },
    { question: "\n" }, { inputs: { cents: 500, pct: 20 } }, { inputs: { cents: 0, pct: 120 } },
  ]) run(1, "shop.blastospec", "--proposal", write({ ...proposal, ...edit }));
  run(1, "shop.blastospec", "--results", "proposal.json");
  run(1, "shop.blastospec", "--proposal", "proposal.json", "--results", "results.json");
  assert.deepEqual(read("shop.blastospec"), spec);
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
  for (const file of ["room.blastospec", "shop.blastospec", "cart.blastospec"]) {
    const { operation, revision, inputs, output, examples } = read(file);
    const plan = run(0, file, "--plan");
    assert.deepEqual(plan, {
      version: 2, operation, revision, inputs, output,
      cases: examples.map(({ id, inputs }) => ({ id, inputs })),
    });
    const report = measure(plan);
    if (file === "room.blastospec") assert.deepEqual(report, measured);
    assert.deepEqual(run(0, file, ...target, "--results", write(report)),
      { state: "examples-match", target: "python", examples: examples.length });
  }
});

function together(code, ...rules) {
  const args = rules.flatMap((rule, index) => index ? ["--also", ...rule] : rule);
  const summary = run(code, ...args, "--json");
  assert.doesNotMatch(JSON.stringify(summary), /private|expected|actual|inputs|\.json/);
  assert.deepEqual(Object.keys(summary).sort(), ["checks", "state", "version"]);
  assert.equal(summary.version, 1);
  const matched = rules.some(rule => rule.includes("--results")) ? "examples-match" : "valid";
  assert.equal(summary.state, { 0: matched, 1: "invalid", 2: "partial", 4: "mismatch" }[code]);
  assert.equal(summary.checks.length, rules.length);
  return summary.checks;
}

test("price lookup, discount and cart total give the same results separately and together", () => {
  const files = ["catalog.blastospec", "shop.blastospec", "cart.blastospec"];
  const reports = files.map(file => measure(run(0, file, "--plan")));
  const args = files.map((file, i) => [file, "--results", write(reports[i], "private-" + file.replace(/\.blastospec$/, ".json")), ...target]);
  const [catalog, shop, cart] = args;
  const matches = together(0, catalog, shop, cart);
  for (const [i, item] of matches.entries()) {
    const separate = run(0, ...args[i]);
    assert.equal(item.report, separate.state);
    assert.equal(item.passed.length, separate.examples);
    assert.deepEqual(item.passed, reports[i].results.map(row => row.id));
  }
  assert.deepEqual(together(2, catalog, ["shop.blastospec"], cart)[1].skipped, ["discount", "empty"]);
  assert.deepEqual(together(2, ["cart.blastospec"], shop, ["catalog.blastospec"])[1], matches[1]);

  // Both the cart and the discount have an example named "empty".
  reports[1].results[1].actual = 1;
  write(reports[1], "private-shop.json");
  const wrong = together(4, cart, shop, ["catalog.blastospec"]);
  assert.deepEqual(wrong[0], matches[2]);
  assert.deepEqual(wrong[1].failed, run(4, ...shop).failed);
  assert.deepEqual(wrong[1].failed, ["empty"]);
  assert.deepEqual(wrong[2].skipped, matches[0].passed);

  reports[2].results[2].inputs.price = "private input";
  write(reports[2], "private-cart.json");
  run(1, ...cart);
  const invalid = together(1, shop, cart, catalog);
  assert.deepEqual(invalid[0], wrong[1]);
  assert.equal(invalid[1].report, "invalid");
  assert.deepEqual(invalid[1].passed, []);
  assert.deepEqual(invalid[1].skipped, matches[2].passed);
  assert.deepEqual(invalid[2], matches[0]);
});

test("two browser reports for the same cart rule agree with the individual checks", () => {
  const cart = read("website/cart-results.json");
  const rule = file => ["website/cart.blastospec", "--results", file, "--target", "blasto-browser"];
  const offline = rule("website/cart-results.json");
  cart.results[1].actual = 1;
  const browser = rule(write(cart, "private-browser.json"));
  const [passing, failing] = together(4, offline, browser);
  assert.equal(passing.passed.length, run(0, ...offline).examples);
  assert.deepEqual(failing.failed, run(4, ...browser).failed);
  assert.deepEqual(failing.failed, ["empty"]);
  const wrong = rule(write(cart, "private-offline.json"));
  assert.deepEqual(together(4, wrong, browser), [failing, failing]);
  cart.target = "blasto-native";
  const stale = rule(write(cart, "private-stale.json"));
  run(1, ...stale);
  const [invalid, other] = together(1, stale, browser);
  assert.deepEqual(invalid.skipped, passing.passed);
  assert.deepEqual(other, failing);
});

function website(name, file, target) {
  return ["website/" + name + ".blastospec", "--results", file, "--target", target];
}

test("tour seats, cart totals and greetings agree alone and together", () => {
  const cart = website("cart", "website/cart-results.json", "blasto-browser");
  const greeting = website("greeting", "website/greeting-results.json", "blasto-worker");
  const partial = together(2, cart, greeting, ["website/tour.blastospec"]);
  assert.deepEqual(partial[2].skipped, ["one-guide", "two-guides", "guests-only"]);
  for (const target of ["blasto-native", "blasto-wasi"]) {
    const file = "website/tour-" + target + ".blastospec";
    const rule = path => website("tour", path, target);
    const all = [cart, greeting, rule(file)];
    const matches = together(0, ...all);
    for (const [i, args] of all.entries()) {
      const single = run(0, ...args);
      assert.equal(matches[i].report, single.state);
      assert.equal(matches[i].target, single.target);
      assert.equal(matches[i].passed.length, single.examples);
    }
    assert.deepEqual(matches.slice(0, 2), partial.slice(0, 2));
    assert.deepEqual(matches[2].passed, partial[2].skipped);

    // Reproduce the booking mistake by counting only paying guests.
    const report = read(file);
    for (const row of report.results) row.actual = row.inputs.guests;
    const wrong = rule(write(report, "private-tour.json"));
    const [tour, ...others] = together(4, wrong, cart, greeting);
    assert.deepEqual(tour.failed, run(4, ...wrong).failed);
    assert.deepEqual(tour.failed, ["one-guide", "two-guides"]);
    assert.deepEqual(tour.passed, ["guests-only"]);
    assert.deepEqual(others, matches.slice(0, 2));

    report.results.at(-1).inputs.staff = 1;
    const stale = rule(write(report, "private-stale.json"));
    const invalid = together(1, cart, greeting, stale);
    assert.equal(invalid[2].report, run(1, ...stale).state);
    assert.deepEqual(invalid[2].skipped, partial[2].skipped);
    assert.deepEqual(invalid.slice(0, 2), others);
  }
});

test("the same tour can pass on native and miss a seat on WASI in either order", () => {
  const cart = website("cart", "website/cart-results.json", "blasto-browser");
  const greeting = website("greeting", "website/greeting-results.json", "blasto-worker");
  const native = website("tour", "website/tour-blasto-native.blastospec", "blasto-native");
  const seats = read("website/tour-blasto-wasi.blastospec");
  seats.results.find(row => row.id === "one-guide").actual = 3;
  const wasi = website("tour", write(seats, "private-wasi.json"), "blasto-wasi");

  const rules = [cart, greeting, native, wasi];
  const checks = together(4, ...rules);
  for (const [index, rule] of rules.entries()) {
    const single = run(rule === wasi ? 4 : 0, ...rule);
    const item = checks[index];
    assert.equal(item.target, single.target);
    assert.equal(item.report, single.state);
    assert.deepEqual(item.failed, single.failed ?? []);
    assert.deepEqual(item.skipped, []);
    if (single.state === "examples-match") assert.equal(item.passed.length, single.examples);
  }
  assert.deepEqual(checks[2].passed, ["one-guide", "two-guides", "guests-only"]);
  assert.deepEqual(checks[3].passed, ["two-guides", "guests-only"]);
  assert.deepEqual(checks[3].failed, ["one-guide"]);
  assert.deepEqual(together(4, ...rules.toReversed()), checks.toReversed());

  const swapped = website("tour", "website/tour-blasto-wasi.blastospec", "blasto-native");
  const [invalid, ...rest] = together(1, swapped, cart, wasi, greeting);
  assert.equal(invalid.target, "blasto-native");
  assert.equal(invalid.report, run(1, ...swapped).state);
  assert.deepEqual(invalid.skipped, checks[2].passed);
  assert.deepEqual(rest, [checks[0], checks[3], checks[1]]);
});

test("all four website reports can fail together without losing a target or an example", () => {
  const rules = [];
  const expected = [];
  for (const [name, file, target, wrong] of [
    ["cart", "cart-results", "blasto-browser", { free: 1 }],
    ["greeting", "greeting-results", "blasto-worker", { override: 200 }],
    ["tour", "tour-blasto-native", "blasto-native", { "one-guide": 3 }],
    ["tour", "tour-blasto-wasi", "blasto-wasi", { "one-guide": 3, "two-guides": 5 }],
  ]) {
    const report = read("website/" + file + (name === "tour" ? ".blastospec" : ".json"));
    const passed = report.results.filter(row => !Object.hasOwn(wrong, row.id)).map(row => row.id);
    for (const [id, value] of Object.entries(wrong)) report.results.find(row => row.id === id).actual = value;
    report.results.reverse();
    const rule = website(name, write(report, "private-" + file + ".json"), target);
    const single = run(4, ...rule);
    assert.deepEqual(single, { state: "mismatch", target, failed: Object.keys(wrong) });
    rules.push(rule);
    expected.push({ operation: report.operation, revision: 1, file: "valid", report: single.state,
      target, passed, failed: single.failed, skipped: [] });
  }
  checkBothOrders(4, rules, expected);

  // A late error invalidates the entire greeting, including the earlier wrong answer.
  const greeting = read("website/greeting-results.json");
  greeting.results[1].actual = 200;
  greeting.results.at(-1).id = "private-id";
  const invalid = website("greeting", write(greeting, "private-invalid.json"), "blasto-worker");
  const [cart, , native, wasi] = rules;
  const [bad, ...others] = together(1, invalid, wasi, cart, native);
  assert.equal(bad.report, run(1, ...invalid).state);
  assert.deepEqual(bad.skipped, ["visit", "override", "post", "head"]);
  assert.deepEqual(bad.passed, []);
  assert.deepEqual(bad.failed, []);
  assert.deepEqual(others, [expected[3], expected[0], expected[2]]);
});

function singleWebsiteCheck(code, args) {
  const single = run(code, ...args);
  const { operation, revision, examples } = read(args[0]);
  const ids = examples.map(row => row.id);
  const item = { operation, revision, file: "valid", report: single.state, target: args.at(-1) };
  if (code === 1) return { ...item, message: "Check this report separately with --results and --target.",
    passed: [], failed: [], skipped: ids };
  assert.equal(single.target, item.target);
  if (code === 0) assert.equal(single.examples, ids.length);
  const failed = single.failed ?? [];
  return { ...item, passed: ids.filter(id => !failed.includes(id)), failed, skipped: [] };
}

function checkBothOrders(code, rules, expected) {
  assert.deepEqual(together(code, ...rules), expected);
  assert.deepEqual(together(code, ...rules.toReversed()), expected.toReversed());
}

test("swapped POST and HEAD requests hide override but leave the free cart failure visible", () => {
  const cart = read("website/cart-results.json");
  const greeting = read("website/greeting-results.json");
  const free = cart.results.find(row => row.id === "free");
  const { override, post, head } = Object.fromEntries(greeting.results.map(row => [row.id, row]));
  assert.deepEqual([post.actual, head.actual], [405, 405]);
  free.actual = 1;
  override.actual = 200;
  const browser = website("cart", write(cart, "private-cart.json"), "blasto-browser");
  const saveGreeting = (results = greeting.results) => write({ ...greeting, results }, "private-greeting.json");
  const worker = website("greeting", saveGreeting(), "blasto-worker");
  const rules = [browser, worker];
  const charged = singleWebsiteCheck(4, browser);
  assert.deepEqual(charged.failed, ["free"]);

  // Even a mistake after override invalidates the whole greeting report.
  [post.inputs.request, head.inputs.request] = [head.inputs.request, post.inputs.request];
  for (const results of [greeting.results, greeting.results.toReversed()]) {
    saveGreeting(results);
    checkBothOrders(1, rules, [charged, singleWebsiteCheck(1, worker)]);
  }
  post.inputs.request = 3;
  for (const request of [3, "private-request"]) {
    head.inputs.request = request;
    saveGreeting();
    checkBothOrders(1, rules, [charged, singleWebsiteCheck(1, worker)]);
  }

  head.inputs.request = 4;
  saveGreeting(greeting.results.toReversed());
  const accepted = singleWebsiteCheck(4, worker);
  assert.deepEqual(accepted.failed, ["override"]);
  checkBothOrders(4, rules, [charged, accepted]);
  override.actual = 400;
  saveGreeting();
  const rejected = singleWebsiteCheck(0, worker);
  checkBothOrders(4, rules, [charged, rejected]);
  free.actual = 0;
  writeFileSync(browser[2], JSON.stringify(cart));
  checkBothOrders(0, rules, [singleWebsiteCheck(0, browser), rejected]);
});

test("two Worker greeting reports keep a failed override visible when the other has stale requests", () => {
  const sample = "website/greeting-results.json";
  const first = read(sample);
  const second = read(sample);
  const worker = file => website("greeting", file, "blasto-worker");
  first.results.find(row => row.id === "override").actual = 200;
  const before = worker(write(first, "private-first.json"));
  const after = worker(join(tmp, "private-second.json"));
  const rules = [before, after];
  const accepted = singleWebsiteCheck(4, before);
  assert.deepEqual(accepted.failed, ["override"]);
  assert.deepEqual(accepted.passed, ["visit", "post", "head"]);

  // A stale request in the second report must hide even its earlier failed GET.
  const { visit, post, head } = Object.fromEntries(second.results.map(row => [row.id, row]));
  visit.actual = 503;
  [post.inputs.request, head.inputs.request] = [head.inputs.request, post.inputs.request];
  const save = report => writeFileSync(after[2], JSON.stringify(report));
  for (const report of [
    second,
    { ...second, results: second.results.toReversed() },
    { ...first, target: "blasto-browser" },
    { ...first, results: first.results.with(-1, { ...first.results.at(-1), id: "private-id" }) },
  ]) {
    save(report);
    const invalid = singleWebsiteCheck(1, after);
    assert.deepEqual(invalid.skipped, ["visit", "override", "post", "head"]);
    checkBothOrders(1, rules, [accepted, invalid]);
  }

  post.inputs.request = 3;
  head.inputs.request = 4;
  second.results.reverse();
  save(second);
  const unavailable = singleWebsiteCheck(4, after);
  assert.deepEqual(unavailable.failed, ["visit"]);
  checkBothOrders(4, rules, [accepted, unavailable]);
  visit.actual = 200;
  save(second);
  const restored = singleWebsiteCheck(0, after);
  checkBothOrders(4, rules, [accepted, restored]);
  copyFileSync(join(here, sample), before[2]);
  checkBothOrders(0, rules, [singleWebsiteCheck(0, before), restored]);
});

test("two website runs show a corrected free item and a failed visit despite a stale first greeting", () => {
  const cart = read("website/cart-results.json");
  const greeting = read("website/greeting-results.json");
  const firstCart = read("website/cart-results.json");
  const firstGreeting = read("website/greeting-results.json");
  firstCart.results.find(row => row.id === "free").actual = 1;
  firstGreeting.results.find(row => row.id === "head").inputs.request = 3;
  cart.results.reverse();
  greeting.results.reverse();
  greeting.results.find(row => row.id === "visit").actual = 503;

  const cart1 = website("cart", write(firstCart, "private-first-cart.json"), "blasto-browser");
  const greeting1 = website("greeting", write(firstGreeting, "private-first-greeting.json"), "blasto-worker");
  const cart2 = website("cart", write(cart, "private-second-cart.json"), "blasto-browser");
  const greeting2 = website("greeting", write(greeting, "private-second-greeting.json"), "blasto-worker");
  const rules = [cart1, greeting1, cart2, greeting2];
  const charged = singleWebsiteCheck(4, cart1);
  const stale = singleWebsiteCheck(1, greeting1);
  const corrected = singleWebsiteCheck(0, cart2);
  const unavailable = singleWebsiteCheck(4, greeting2);
  assert.deepEqual(charged.failed, ["free"]);
  assert.ok(corrected.passed.includes("free"));
  assert.deepEqual(stale.skipped, ["visit", "override", "post", "head"]);
  assert.deepEqual(unavailable.failed, ["visit"]);
  checkBothOrders(1, rules, [charged, stale, corrected, unavailable]);
  assert.deepEqual(together(1, cart2, greeting2, cart1, greeting1), [corrected, unavailable, charged, stale]);

  // An invalid second cart also withholds the correction. Both failures still count.
  const malformed = structuredClone(cart);
  malformed.results.at(-1).id = "private-id";
  writeFileSync(cart2[2], JSON.stringify(malformed));
  checkBothOrders(1, rules, [charged, stale, singleWebsiteCheck(1, cart2), unavailable]);
  writeFileSync(cart2[2], JSON.stringify(cart));

  // Only a valid first greeting can establish that visit passed before.
  copyFileSync(join(here, "website/greeting-results.json"), greeting1[2]);
  const available = singleWebsiteCheck(0, greeting1);
  assert.ok(available.passed.includes("visit"));
  checkBothOrders(4, rules, [charged, available, corrected, unavailable]);
  copyFileSync(cart2[2], cart1[2]);
  checkBothOrders(4, rules, [corrected, available, corrected, unavailable]);
  copyFileSync(greeting1[2], greeting2[2]);
  checkBothOrders(0, rules, [corrected, available, corrected, available]);
});

function greetingDraft(changes, ...messages) {
  const baseline = "website/greeting.blastospec";
  const draft = write({ ...read(baseline), ...changes }, "private-draft.json");
  const cart = read("website/cart-results.json");
  cart.results.find(row => row.id === "free").actual = 1;
  const cart1 = website("cart", write(cart, "private-first-cart.json"), "blasto-browser");
  const cart2 = website("cart", "website/cart-results.json", "blasto-browser");
  const charged = singleWebsiteCheck(4, cart1);
  const corrected = singleWebsiteCheck(0, cart2);
  assert.deepEqual(charged.failed, ["free"]);
  assert.ok(corrected.passed.includes("free"));

  const sample = "website/greeting-results.json";
  const second = read(sample);
  second.results.reverse();
  second.results.find(row => row.id === "visit").actual = 503;
  const worker = (spec, file) => [spec, "--results", file, "--target", "blasto-worker"];
  const file = write(second, "private-second-greeting.json");
  const before = worker(baseline, sample);
  const after = worker(baseline, file);
  const matched = singleWebsiteCheck(0, before);
  const failedVisit = singleWebsiteCheck(4, after);
  assert.deepEqual(failedVisit.failed, ["visit"]);
  const original = [charged, matched, corrected, failedVisit];
  checkBothOrders(4, [cart1, before, cart2, after], original);

  const review = { state: "review-needed", changes: messages };
  assert.deepEqual(run(3, draft, "--against", baseline), review);
  assert.deepEqual(run(3, draft, "--against", baseline, "--plan"), { state: "review-needed" });
  const rules = [cart1, worker(draft, sample), cart2, worker(draft, file)];
  return { baseline, review, after, rules, original };
}

function checkStaleGreetings(changes, message) {
  const { baseline, review, after, rules, original } = greetingDraft(changes, message);
  const [cart1, first, cart2, last] = rules;
  const [charged, , corrected, failedVisit] = original;
  // Neither old greeting counts against the draft, even the one that passed.
  const skipped = singleWebsiteCheck(1, first);
  assert.equal(skipped.revision, changes.revision ?? 1);
  assert.deepEqual(skipped.skipped, ["visit", "override", "post", "head"]);
  assert.deepEqual(singleWebsiteCheck(1, last), skipped);
  checkBothOrders(1, rules, [charged, skipped, corrected, skipped]);
  checkBothOrders(1, [cart1, first, cart2, after], [charged, skipped, corrected, failedVisit]);

  const current = { ...read(first[2]), ...changes };
  const matching = first.with(2, write(current, "private-current.json"));
  const passed = singleWebsiteCheck(0, matching);
  checkBothOrders(1, [cart1, matching, cart2, last], [charged, passed, corrected, skipped]);
  assert.deepEqual(run(3, ...matching, "--against", baseline), review);
  current.results.at(-1).id = "private-id";
  const invalid = first.with(2, write(current, "private-invalid.json"));
  assert.deepEqual(singleWebsiteCheck(1, invalid), skipped);
  checkBothOrders(1, [cart1, invalid, cart2, matching], [charged, skipped, corrected, passed]);
}

test("a revised greeting skips both old reports but keeps both carts and still needs review", () => {
  checkStaleGreetings({ revision: 2 }, "Changed revision from 1 to 2.");
});

test("a wider request limit skips both greetings at the same revision and still needs review", () => {
  const { inputs } = read("website/greeting.blastospec");
  inputs.request.max = 5;
  checkStaleGreetings({ inputs }, "Changed input request from 1 through 4 request_id to 1 through 5 request_id.");
});

test("changing only the expected visit status reverses which greeting passes but still needs review", () => {
  const { examples } = read("website/greeting.blastospec");
  examples.find(row => row.id === "visit").expected = 503;
  const { baseline, review, rules, original } = greetingDraft({ examples },
    "Changed example visit from (request=1 → 200) to (request=1 → 503).");
  const [, first, , last] = rules;
  const [charged, matched, corrected, failedVisit] = original;
  assert.deepEqual(singleWebsiteCheck(4, first), failedVisit);
  assert.deepEqual(singleWebsiteCheck(0, last), matched);
  checkBothOrders(4, rules, [charged, failedVisit, corrected, matched]);
  for (const report of [first, last]) {
    assert.deepEqual(run(3, ...report, "--against", baseline), review);
  }

  // A bad final row still rules out the whole report, even after a failed visit.
  const broken = read(first[2]);
  broken.results.at(-1).id = "private-id";
  const invalid = first.with(2, write(broken, "private-invalid.json"));
  checkBothOrders(1, rules.with(1, invalid), [charged, singleWebsiteCheck(1, invalid), corrected, matched]);
});

test("rewording the visit rule leaves both runs unchanged and needs review without quoting the rule", () => {
  const { examples } = read("website/greeting.blastospec");
  const visit = examples.find(row => row.id === "visit");
  visit.rule = "A normal GET request returns HTTP 200.";
  const { baseline, review, rules, original } = greetingDraft({ examples }, "Changed rule text for example visit.");
  const [, first, , last] = rules;
  assert.deepEqual(run(0, first[0], "--plan"), run(0, baseline, "--plan"));
  assert.deepEqual(singleWebsiteCheck(0, first), original[1]);
  assert.deepEqual(singleWebsiteCheck(4, last), original[3]);
  checkBothOrders(4, rules, original);
  for (const report of [first, last]) {
    assert.deepEqual(run(3, ...report, "--against", baseline), review);
  }

  // A rule must fit on one line. Only the report using the malformed copy is skipped.
  visit.rule += "\nprivate-note";
  const malformed = first.with(0, write({ ...read(baseline), examples }, "private-malformed.json"));
  run(1, ...malformed, "--against", baseline);
  const invalid = { file: "invalid", report: "skipped", passed: [], failed: [], skipped: [],
    message: "Check this spec separately. Use a single-call spec (versions 1–3)." };
  checkBothOrders(1, rules.with(1, malformed), original.with(1, invalid));
});

test("renaming visit skips both old greeting reports and needs review as a removal and addition", () => {
  const { examples } = read("website/greeting.blastospec");
  examples.find(row => row.id === "visit").id = "welcome";
  const { baseline, review, rules, original } = greetingDraft({ examples },
    "Removed visit (request=1 → 200).", "Added welcome (request=1 → 200).");
  const [cart1, first, cart2, last] = rules;
  const [charged, , corrected] = original;
  const plan = run(0, baseline, "--plan");
  plan.cases.find(row => row.id === "visit").id = "welcome";
  assert.deepEqual(run(0, first[0], "--plan"), plan);

  const stale = singleWebsiteCheck(1, first);
  assert.deepEqual(stale.skipped, ["welcome", "override", "post", "head"]);
  assert.deepEqual(singleWebsiteCheck(1, last), stale);
  checkBothOrders(1, rules, [charged, stale, corrected, stale]);

  // Simulate reports for the new plan without touching the saved observations.
  function renamed(rule, name) {
    const report = read(rule[2]);
    report.results.find(row => row.id === "visit").id = "welcome";
    return rule.with(2, write(report, name));
  }
  const before = renamed(first, "private-first-welcome.json");
  const after = renamed(last, "private-last-welcome.json");
  const passed = singleWebsiteCheck(0, before);
  const failed = singleWebsiteCheck(4, after);
  assert.deepEqual(passed.passed, stale.skipped);
  assert.deepEqual(failed.failed, ["welcome"]);
  checkBothOrders(1, [cart1, first, cart2, after], [charged, stale, corrected, failed]);
  checkBothOrders(4, [cart1, before, cart2, after], [charged, passed, corrected, failed]);
  for (const report of [first, before, after]) {
    assert.deepEqual(run(3, ...report, "--against", baseline), review);
  }

  const broken = read(before[2]);
  broken.results.at(-1).id = "private-id";
  const invalid = before.with(2, write(broken, "private-invalid.json"));
  assert.deepEqual(singleWebsiteCheck(1, invalid), stale);
  checkBothOrders(1, [cart1, invalid, cart2, after], [charged, stale, corrected, failed]);
});

function checkTwoCarts(browserFailure) {
  const cart = file => website("cart", file, "blasto-browser");
  const sample = "website/cart-results.json";
  const offline = read(sample);
  const browser = read(sample);
  const seats = read("website/tour-blasto-wasi.blastospec");
  offline.results.find(row => row.id === "free").actual = 1;
  browser.results.find(row => row.id === browserFailure).actual = 1;
  offline.results.reverse();
  seats.results.find(row => row.id === "one-guide").actual = 3;

  const first = cart(write(offline, "private-offline.json"));
  const browserFile = write(browser, "private-browser.json");
  const last = cart(browserFile);
  const greeting = website("greeting", "website/greeting-results.json", "blasto-worker");
  const native = website("tour", "website/tour-blasto-native.blastospec", "blasto-native");
  const wasi = website("tour", write(seats, "private-wasi.json"), "blasto-wasi");
  const rules = [first, greeting, native, wasi, last];
  const checks = together(4, ...rules);
  assert.deepEqual(checks.map(item => item.failed), [["free"], [], [], ["one-guide"], [browserFailure]]);
  for (const [i, args] of rules.entries()) {
    assert.deepEqual(checks[i], singleWebsiteCheck(checks[i].failed.length ? 4 : 0, args));
  }
  return { rules, checks, offline, browser, browserFile };
}

test("two carts on the same target keep separate results beside the greeting and both tours", () => {
  const { rules, checks, browser } = checkTwoCarts("empty");
  const middle = rules.slice(1, 4);
  const others = checks.slice(1, 4);
  assert.deepEqual(together(4, rules[4], ...middle, rules[0]), [checks[4], ...others, checks[0]]);

  // A stale final input must also discard the earlier failure in just this copy.
  browser.results.at(-1).inputs.price = 54321;
  const stale = website("cart", write(browser, "private-stale.json"), "blasto-browser");
  const invalid = together(1, rules[0], ...middle, stale);
  assert.deepEqual(invalid.slice(0, 4), checks.slice(0, 4));
  const skipped = invalid[4];
  assert.deepEqual(skipped, { ...checks[4], report: run(1, ...stale).state,
    message: "Check this report separately with --results and --target.",
    skipped: ["three", "empty", "free", "four"], passed: [], failed: [] });
  assert.doesNotMatch(JSON.stringify(invalid), /54321/);
  assert.deepEqual(together(1, stale, ...middle, rules[0]), [skipped, ...others, checks[0]]);
});

test("the other cart and WASI still fail after one cart is fixed and the greeting returns", () => {
  const { rules, checks, browser, browserFile } = checkTwoCarts("free");
  const worker = checks[1];
  assert.deepEqual(worker.passed, ["visit", "override", "post", "head"]);
  const greetingFile = join(tmp, "private-returning.json");
  const greeting = website("greeting", greetingFile, "blasto-worker");
  const skipped = { operation: worker.operation, revision: worker.revision, file: "valid",
    report: "skipped", passed: [], failed: [], skipped: worker.passed };
  const invalid = { ...skipped, target: worker.target, report: run(1, ...greeting).state,
    message: "Check this report separately with --results and --target." };
  const mixed = rules.with(1, greeting);
  checkBothOrders(1, mixed, checks.with(1, invalid));

  // With no report requested, only the three mismatches affect the exit code.
  const draft = [rules[1][0]];
  assert.deepEqual(run(0, ...draft), { state: "valid", examples: 4 });
  assert.deepEqual(together(4, ...rules.with(1, draft)), checks.with(1, skipped));

  // Keep all five paths fixed. Only the browser cart now gets the free item right.
  browser.results.find(row => row.id === "free").actual = 0;
  writeFileSync(browserFile, JSON.stringify(browser));
  const single = run(0, ...rules.at(-1));
  assert.deepEqual(single, { state: "examples-match", target: "blasto-browser", examples: 4 });
  const corrected = checks.with(-1, { ...checks.at(-1), report: single.state,
    passed: ["three", "empty", "free", "four"], failed: [] });
  checkBothOrders(1, mixed, corrected.with(1, invalid));

  // A file with a bad final ID still leaves all four greetings unchecked.
  const bad = read("website/greeting-results.json");
  bad.results.at(-1).id = "private-id";
  writeFileSync(greetingFile, JSON.stringify(bad));
  assert.equal(run(1, ...greeting).state, invalid.report);
  checkBothOrders(1, mixed, corrected.with(1, invalid));

  copyFileSync(join(here, "website/greeting-results.json"), greetingFile);
  assert.deepEqual(run(0, ...greeting), { state: worker.report, target: worker.target, examples: 4 });
  checkBothOrders(4, mixed, corrected);
});

test("a missing cart price and an omitted greeting leave both tour failures visible", () => {
  const report = read("website/cart-results.json");
  const free = report.results.find(row => row.id === "free");
  assert.equal(free.actual, 0);
  delete free.inputs.price;
  const cart = website("cart", write(report, "private-cart.json"), "blasto-browser");
  const greeting = ["website/greeting.blastospec"];
  assert.deepEqual(run(1, ...cart), { state: "invalid", message: "Missing input price for example free." });
  assert.deepEqual(run(0, ...greeting), { state: "valid", examples: 4 });

  const priced = website("cart", "website/cart-results.json", "blasto-browser");
  const tours = [];
  const failures = [];
  for (const target of ["blasto-native", "blasto-wasi"]) {
    const file = "website/tour-" + target + ".blastospec";
    const seats = read(file);
    seats.results.find(row => row.id === "one-guide").actual = 3;
    const tour = website("tour", write(seats, "private-" + target + ".json"), target);
    assert.deepEqual(run(4, ...tour), { state: "mismatch", target, failed: ["one-guide"] });

    const checks = together(1, cart, greeting, tour);
    assert.deepEqual(checks, [
      { operation: "website.cart.total.v1", revision: 1, file: "valid", report: "invalid", target: "blasto-browser",
        passed: [], failed: [], skipped: ["three", "empty", "free", "four"],
        message: "Check this report separately with --results and --target." },
      { operation: "website.greeting.status.v1", revision: 1, file: "valid", report: "skipped",
        passed: [], failed: [], skipped: ["visit", "override", "post", "head"] },
      { operation: "website.tour.seats.v1", revision: 1, file: "valid", report: "mismatch", target,
        passed: ["two-guides", "guests-only"], failed: ["one-guide"], skipped: [] },
    ]);
    assert.deepEqual(together(1, tour, greeting, cart), checks.toReversed());
    tours.push(tour);
    failures.push(checks[2]);

    // Restore one report at a time. Each remaining problem still determines the exit code.
    const fixed = website("tour", file, target);
    const mismatch = together(4, priced, greeting, tour);
    assert.deepEqual(mismatch[0].passed, checks[0].skipped);
    assert.deepEqual(mismatch.slice(1), checks.slice(1));
    const partial = together(2, priced, greeting, fixed);
    assert.deepEqual(partial.slice(0, 2), mismatch.slice(0, 2));
    assert.deepEqual(partial[2].passed, ["one-guide", "two-guides", "guests-only"]);
  }

  const mixed = together(1, cart, greeting, ...tours);
  assert.deepEqual(mixed, [...together(1, cart, greeting), ...failures]);
  assert.deepEqual(together(1, ...tours.toReversed(), greeting, cart), mixed.toReversed());
  assert.deepEqual(together(4, priced, greeting, ...tours).slice(1), mixed.slice(1));
});

test("only the assigned guides on board need seats", () => {
  const file = "tour-riders.blastospec";
  const plan = run(0, file, "--plan");
  const ids = ["no-guides-riding", "one-guide-riding", "both-guides-riding"];
  assert.deepEqual(plan.cases, ids.map((id, riding) => ({ id, inputs: { guests: 4, assigned: 2, riding } })));
  assert.doesNotMatch(JSON.stringify(plan), /expected|purpose|rule/);
  const report = measure(plan);
  assert.deepEqual(report.results.map(row => row.actual), [4, 5, 6]);

  const cart = website("cart", "website/cart-results.json", "blasto-browser");
  const greeting = website("greeting", "website/greeting-results.json", "blasto-worker");
  const rule = path => [file, "--results", path, ...target];
  const python = write(report, "private-riders.json");
  const riders = rule(python);
  const single = run(0, ...riders);
  const matched = together(0, cart, greeting, riders);
  assert.deepEqual(matched[2], {
    operation: "tour.riders.seats.v1", revision: 1, file: "valid", report: single.state, target: single.target,
    passed: ids, failed: [], skipped: [],
  });
  assert.equal(single.examples, ids.length);
  assert.deepEqual(together(2, cart, greeting, [file])[2].skipped, ids);

  const allAssigned = structuredClone(report);
  for (const row of allAssigned.results) row.actual = row.inputs.guests + row.inputs.assigned;
  const wrong = rule(write(allAssigned, "private-assigned.json"));
  const failed = run(4, ...wrong).failed;
  assert.deepEqual(failed, ids.slice(0, 2));
  for (const build of ["blasto-native", "blasto-wasi"]) {
    const measured = "website/tour-riders-" + build + ".blastospec";
    const args = [file, "--results", measured, "--target", build];
    assert.deepEqual(run(0, file, "--compare", "python", python, build, measured), {
      state: "examples-match", sourceTarget: "python", candidateTarget: build, examples: ids.length,
    });
    const results = together(0, cart, greeting, args);
    assert.deepEqual(results, [matched[0], matched[1], { ...matched[2], target: build }]);
    assert.equal(run(0, ...args).examples, results[2].passed.length);

    const tour = website("tour", "website/tour-" + build + ".blastospec", build);
    const all = together(0, cart, greeting, riders, tour);
    assert.deepEqual(all.slice(0, 3), matched);
    assert.equal(all[3].passed.length, run(0, ...tour).examples);
    const [failure, ...others] = together(4, wrong, cart, greeting, tour);
    assert.deepEqual(failure, { ...matched[2], report: "mismatch", failed, passed: ids.slice(2) });
    assert.deepEqual(others, [matched[0], matched[1], all[3]]);
  }

  // A late error invalidates the whole report, even after two wrong answers.
  allAssigned.results.at(-1).inputs.riding = 1;
  const stale = structuredClone(report);
  stale.results[1].inputs.assigned = 1;
  for (const invalid of [
    rule(join(tmp, "private-missing.json")),
    rule(write(allAssigned, "private-stale-riders.json")),
    rule(write(stale, "private-stale-assignment.json")),
    rule(write({ ...report, target: "private" }, "private-target.json")),
    [file, "--results", "website/tour-blasto-native.blastospec", "--target", "blasto-native"],
  ]) {
    const checks = together(1, cart, greeting, invalid);
    assert.deepEqual(checks.slice(0, 2), matched.slice(0, 2));
    assert.deepEqual(checks[2], {
      ...matched[2], target: invalid.at(-1), report: run(1, ...invalid).state, passed: [], skipped: ids,
      message: "Check this report separately with --results and --target.",
    });
  }
});

test("an unknown count cannot stand in for zero guides on the return trip", () => {
  const file = "tour-riders.blastospec";
  const plan = run(0, file, "--plan");
  // Put the zero last. Even a correct total would hide a runner that silently filled in zero.
  plan.cases.reverse();
  const report = measure(plan);
  const back = report.results.at(-1);
  assert.equal(back.inputs.riding, 0);
  assert.equal(back.actual, 4);
  const save = () => write(report, "private-return.json");
  const check = () => run(1, file, "--results", save(), ...target);
  const native = "website/tour-riders-blasto-native.blastospec";
  const compare = code => run(code, file, "--compare", "blasto-native", native, "python", save());
  assert.equal(compare(0).examples, 3);

  delete plan.cases.at(-1).inputs.riding;
  measure(plan, 1);
  delete back.inputs.riding;
  const missing = { state: "invalid", message: "Missing input riding for example no-guides-riding." };
  assert.deepEqual(check(), missing);
  assert.deepEqual(compare(1), missing);

  for (const invalid of [null, "0", { missing: true }]) {
    plan.cases.at(-1).inputs.riding = invalid;
    measure(plan, 1);
    back.inputs.riding = invalid;
    assert.equal(check().message, "riding needs a whole number from 0 to 2.");
  }
  // Only name fields from the draft, in alphabetical order.
  back.inputs = { private: "private text" };
  assert.equal(check().message, "Missing input assigned for example no-guides-riding.");
});

test("inconsistent guide counts stop measurement without a partial report", () => {
  const plan = run(0, "tour-riders.blastospec", "--plan");
  plan.cases.at(-1).inputs.assigned = 1;
  measure(plan, 1);
});

function websiteDrafts() {
  const files = ["cart", "greeting", "growth-reserve", "growth-build", "steakhouse"]
    .map(name => "website/" + name + ".blastospec");
  const plans = files.map(file => run(0, file, "--plan"));

  // Synthetic restaurant reports use answer-free plans. No site or account is needed.
  function sample({ cases, ...plan }, observe) {
    return { ...plan, target: "blasto-native",
      results: cases.map(({ id, inputs }) => ({ id, inputs, actual: observe(inputs) })) };
  }
  const reports = [
    read("website/cart-results.json"), read("website/greeting-results.json"),
    sample(plans[2], ({ has_link, verified }) => has_link && verified),
    sample(plans[3], ({ connected, approved }) => connected && approved),
    sample(plans[4], ({ requests }) => Math.min(1, requests)),
  ];
  const targets = ["blasto-browser", "blasto-worker", "blasto-native", "blasto-native", "blasto-native"];
  const saveReport = (i, report = reports[i]) => write(report, "private-" + i + ".json");
  const rules = files.map((file, i) => [file, "--results", saveReport(i), "--target", targets[i]]);
  return { files, plans, reports, targets, saveReport, rules };
}

test("all five website drafts keep their own results, failures and skipped examples", () => {
  const { files, plans, reports, targets, saveReport, rules } = websiteDrafts();
  const ids = plans.map(plan => plan.cases.map(row => row.id));
  const skipped = together(0, ...files.map(file => [file]));
  const matched = together(0, ...rules);
  for (const [i, rule] of rules.entries()) {
    const single = run(0, ...rule);
    const { operation, revision } = plans[i];
    assert.deepEqual(matched[i], { operation, revision, file: "valid", report: single.state, target: targets[i],
      passed: ids[i], failed: [], skipped: [] });
    assert.equal(single.examples, ids[i].length);
    assert.deepEqual(skipped[i], { operation, revision, file: "valid", report: "skipped",
      passed: [], failed: [], skipped: ids[i] });
  }
  const [cart, greeting, reserve, build, table] = rules;
  assert.deepEqual(together(2, cart, greeting, [reserve[0]], [build[0]], [table[0]]),
    [...matched.slice(0, 2), ...skipped.slice(2)]);

  // A build without approval and a lost confirmation are independent failures.
  reports[3].results[2].actual = 1;
  reports[4].results[2].actual = 0;
  saveReport(3);
  saveReport(4);
  const wrong = together(4, table, build, reserve, [greeting[0]], cart);
  assert.deepEqual(wrong[0].failed, run(4, ...table).failed);
  assert.deepEqual(wrong[0].failed, ["two"]);
  assert.deepEqual(wrong[0].passed, ["none", "one"]);
  assert.deepEqual(wrong[1].failed, run(4, ...build).failed);
  assert.deepEqual(wrong[1].failed, ["pending"]);
  assert.deepEqual(wrong[1].passed, ["suggested", "disconnected", "approved"]);
  assert.deepEqual(wrong.slice(2), [matched[2], skipped[1], matched[0]]);

  // An in-range but stale price appears in the individual diagnostic only.
  reports[0].results[0].actual = 87654;
  reports[0].results.at(-1).inputs.price = 54321;
  saveReport(0);
  assert.match(run(1, ...cart).message, /54321/);
  const swapped = [reserve[0], "--results", build[2], "--target", "blasto-native"];
  run(1, ...swapped);
  const invalid = together(1, cart, greeting, swapped, build, table);
  assert.doesNotMatch(JSON.stringify(invalid), /54321|87654/);
  for (const i of [0, 2]) {
    assert.equal(invalid[i].report, "invalid");
    assert.deepEqual(invalid[i].passed, []);
    assert.deepEqual(invalid[i].failed, []);
    assert.deepEqual(invalid[i].skipped, ids[i]);
  }
  assert.deepEqual(invalid[1], matched[1]);
  assert.deepEqual(invalid.slice(3), [wrong[1], wrong[0]]);
});

test("native and WASI test builds keep pending and unchecked failures visible with one build missing", () => {
  const { reports: [, , reserve, build] } = websiteDrafts();
  reserve.results.find(row => row.id === "unchecked").actual = 1;
  const saveBuild = report => write(report, "private-build-" + report.target + ".json");
  const targets = ["blasto-native", "blasto-wasi"];
  for (const [target, other] of [targets, targets.toReversed()]) {
    const early = structuredClone({ ...build, target });
    early.results.find(row => row.id === "pending").actual = 1;
    const first = website("growth-build", saveBuild(early), target);
    const second = website("growth-build", saveBuild({ ...build, target: other }), other);
    const link = website("growth-reserve", write({ ...reserve, target: other }, "private-link.json"), other);
    const pending = singleWebsiteCheck(4, first);
    const unchecked = singleWebsiteCheck(4, link);
    assert.deepEqual(pending.failed, ["pending"]);
    assert.deepEqual(unchecked.failed, ["unchecked"]);

    rmSync(second[2]);
    const missing = singleWebsiteCheck(1, second);
    checkBothOrders(1, [first, second], [pending, missing]);
    checkBothOrders(1, [first, second, link], [pending, missing, unchecked]);

    // A stale last input hides the earlier failure on this target only.
    const stale = structuredClone(early);
    stale.results.at(-1).inputs.approved = 0;
    saveBuild(stale);
    const invalid = singleWebsiteCheck(1, first);
    checkBothOrders(1, [first, second, link], [invalid, missing, unchecked]);

    saveBuild({ ...build, target: other });
    const matched = singleWebsiteCheck(0, second);
    checkBothOrders(1, [first, second], [invalid, matched]);
    saveBuild(early);
    checkBothOrders(4, [first, second], [pending, matched]);
    saveBuild({ ...build, target });
    checkBothOrders(0, [first, second], [singleWebsiteCheck(0, first), matched]);
  }
});

test("a stale Reserve report skips one target while unchecked and pending still fail", () => {
  const { reports: [, , reserve, build], rules: [, , , buildRule], saveReport } = websiteDrafts();
  build.results.find(row => row.id === "pending").actual = 1;
  saveReport(3);
  const pending = singleWebsiteCheck(4, buildRule);
  assert.deepEqual(pending.failed, ["pending"]);

  const early = structuredClone(reserve);
  early.results.find(row => row.id === "unchecked").actual = 1;
  const hidden = structuredClone(reserve);
  hidden.results.reverse();
  hidden.results.find(row => row.id === "ready").actual = 0;
  // A stale last input must hide even the first row's failure.
  const stale = structuredClone(hidden);
  stale.results.at(-1).inputs.has_link = 1;
  const malformed = structuredClone(hidden);
  malformed.results.at(-1).id = "private-id";

  const save = (target, report) => write({ ...report, target }, "private-" + target + "-reserve.json");
  const targets = ["blasto-native", "blasto-wasi"];
  for (const [target, other] of [targets, targets.toReversed()]) {
    const first = website("growth-reserve", save(target, reserve), target);
    const second = website("growth-reserve", save(other, early), other);
    const unchecked = singleWebsiteCheck(4, second);
    assert.deepEqual(unchecked.failed, ["unchecked"]);
    const rules = [first, second, buildRule];
    for (const report of [null, malformed, stale]) {
      if (report) save(target, report);
      else rmSync(first[2]);
      checkBothOrders(1, rules, [singleWebsiteCheck(1, first), unchecked, pending]);
    }

    save(target, hidden);
    const ready = singleWebsiteCheck(4, first);
    assert.deepEqual(ready.failed, ["ready"]);
    checkBothOrders(4, rules, [ready, unchecked, pending]);
    save(target, reserve);
    const fixed = singleWebsiteCheck(0, first);
    checkBothOrders(4, rules, [fixed, unchecked, pending]);
    save(other, reserve);
    checkBothOrders(4, rules, [fixed, singleWebsiteCheck(0, second), pending]);
  }
});

test("both targets can miss the last table and recover separately while pending still fails", () => {
  const { reports: [, , , build, table], rules: [, , , buildRule], saveReport } = websiteDrafts();
  build.results.find(row => row.id === "pending").actual = 1;
  saveReport(3);
  const pending = singleWebsiteCheck(4, buildRule);
  assert.deepEqual(pending.failed, ["pending"]);

  const lost = structuredClone(table);
  lost.results.reverse();
  lost.results.find(row => row.id === "two").actual = 0;
  // A stale last row must withhold even the earlier failure on this target.
  const stale = structuredClone(lost);
  stale.results.find(row => row.id === "none").inputs.requests = 1;
  const extra = structuredClone(table);
  extra.results.find(row => row.id === "two").actual = 2;

  const save = (target, report) => write({ ...report, target }, "private-" + target + ".json");
  const targets = ["blasto-native", "blasto-wasi"];
  const tables = targets.map(target => website("steakhouse", save(target, lost), target));
  const missed = tables.map(rule => singleWebsiteCheck(4, rule));
  assert.deepEqual(missed.map(item => item.failed), [["two"], ["two"]]);
  checkBothOrders(4, tables, missed);
  const rules = [...tables, buildRule];
  const failures = [...missed, pending];
  checkBothOrders(4, rules, failures);
  for (const [i, target] of targets.entries()) {
    save(target, table);
    const fixed = singleWebsiteCheck(0, tables[i]);
    checkBothOrders(4, tables, missed.with(i, fixed));
    checkBothOrders(4, rules, failures.with(i, fixed));
    for (const report of [stale, extra, null]) {
      if (report) save(target, report);
      else rmSync(tables[i][2]);
      checkBothOrders(1, rules, failures.with(i, singleWebsiteCheck(1, tables[i])));
    }
    save(target, lost);
  }
  for (const target of targets) save(target, table);
  const fixed = tables.map(rule => singleWebsiteCheck(0, rule));
  checkBothOrders(0, tables, fixed);
  checkBothOrders(4, rules, [...fixed, pending]);
});

test("all six restaurant reports keep failures separate beside the cart and greeting", () => {
  const { rules: [cart, greeting], reports: [, , reserve, build, table] } = websiteDrafts();
  const targets = ["blasto-native", "blasto-wasi"];
  for (const [first, other] of [targets, targets.toReversed()]) {
    function restaurant(target) {
      return [reserve, build, table].map((report, i) => {
        const name = ["growth-reserve", "growth-build", "steakhouse"][i];
        const path = write({ ...report, target }, "private-" + target + "-" + name + ".json");
        return website(name, path, target);
      });
    }
    const rules = [cart, greeting, ...restaurant(first), ...restaurant(other)];
    const matched = rules.map(rule => singleWebsiteCheck(0, rule));
    assert.equal(matched.flatMap(item => item.passed).length, 30);
    checkBothOrders(0, rules, matched);

    const link = structuredClone({ ...reserve, target: first });
    link.results.find(row => row.id === "unchecked").actual = 1;
    const early = structuredClone({ ...build, target: other });
    early.results.find(row => row.id === "pending").actual = 1;
    const lost = structuredClone({ ...table, target: other });
    lost.results.find(row => row.id === "two").actual = 0;
    const save = (i, report) => writeFileSync(rules[i][2], JSON.stringify(report));
    save(2, link);
    save(6, early);
    save(7, lost);
    const wrong = matched.with(2, singleWebsiteCheck(4, rules[2]))
      .with(6, singleWebsiteCheck(4, rules[6])).with(7, singleWebsiteCheck(4, rules[7]));
    assert.deepEqual(wrong.map(item => item.failed), [[], [], ["unchecked"], [], [], [], ["pending"], ["two"]]);

    // Swap the passing and failing confirmations. Restore each in isolation.
    const confirmed = { ...table, target: first };
    save(4, lost);
    save(7, confirmed);
    const swapped = wrong.with(4, singleWebsiteCheck(1, rules[4])).with(7, singleWebsiteCheck(1, rules[7]));
    checkBothOrders(1, rules, swapped);
    save(4, confirmed);
    checkBothOrders(1, rules, swapped.with(4, wrong[4]));
    save(4, lost);
    save(7, lost);
    checkBothOrders(1, rules, swapped.with(7, wrong[7]));
    save(4, confirmed);

    // The stale link hides unchecked. The missing confirmations hide two, but pending still fails.
    const stale = structuredClone(link);
    stale.results.at(-1).inputs.verified = 0;
    save(2, stale);
    rmSync(rules[7][2]);
    const invalid = wrong.with(2, singleWebsiteCheck(1, rules[2]));
    const missing = singleWebsiteCheck(1, rules[7]);
    checkBothOrders(1, rules, invalid.with(7, missing));
    save(7, lost);
    checkBothOrders(1, rules, invalid);
    save(2, link);
    checkBothOrders(4, rules, wrong);
  }
});

test("eight reports keep cart, tour and restaurant failures separate as missing or invalid reports return", () => {
  const { rules: [offline, greeting, reserve, build, table], reports, saveReport } = websiteDrafts();
  const browser = website("cart", "website/cart-results.json", "blasto-browser");
  const native = website("tour", "website/tour-blasto-native.blastospec", "blasto-native");
  const seats = read("website/tour-blasto-wasi.blastospec");
  const wasi = website("tour", write(seats, "private-wasi.json"), "blasto-wasi");
  const rules = [offline, greeting, native, wasi, browser, reserve, build, table];
  const matched = rules.map(rule => singleWebsiteCheck(0, rule));
  assert.equal(matched.flatMap(item => item.passed).length, 29);
  checkBothOrders(0, rules, matched);

  reports[0].results.find(row => row.id === "free").actual = 1;
  saveReport(0);
  seats.results.find(row => row.id === "one-guide").actual = 3;
  writeFileSync(wasi[2], JSON.stringify(seats));
  reports[3].results.find(row => row.id === "pending").actual = 1;
  saveReport(3);
  const wrong = matched.with(0, singleWebsiteCheck(4, offline))
    .with(3, singleWebsiteCheck(4, wasi)).with(6, singleWebsiteCheck(4, build));
  assert.deepEqual(wrong.map(item => item.failed), [["free"], [], [], ["one-guide"], [], [], ["pending"], []]);
  checkBothOrders(4, rules, wrong);

  // A bad final ID hides the earlier pending failure until this report is valid again.
  const bad = structuredClone(reports[3]);
  bad.results.at(-1).id = "private-id";
  saveReport(3, bad);
  rmSync(greeting[2]);
  const missing = wrong.with(1, singleWebsiteCheck(1, greeting));
  checkBothOrders(1, rules, missing.with(6, singleWebsiteCheck(1, build)));

  saveReport(3);
  checkBothOrders(1, rules, missing);
  saveReport(1);
  checkBothOrders(4, rules, wrong);
});

function eightReportsWithFailures() {
  const { rules: firstFive, checks, offline, browser } = checkTwoCarts("empty");
  const { rules: [, , reserve, build, table], reports, saveReport } = websiteDrafts();
  const [, , reserveReport, buildReport] = reports;
  const rules = [...firstFive, reserve, build, table];
  buildReport.results.find(row => row.id === "pending").actual = 1;
  saveReport(3);
  const expected = [...checks, singleWebsiteCheck(0, reserve),
    singleWebsiteCheck(4, build), singleWebsiteCheck(0, table)];
  assert.deepEqual(expected[6].failed, ["pending"]);
  return { rules, expected, offline, browser, reserve, build, reserveReport, buildReport, saveReport };
}

test("eight reports keep both cart failures visible when Reserve and build reports are swapped", () => {
  const { rules, expected, reserve, build, reserveReport, buildReport, saveReport } = eightReportsWithFailures();
  checkBothOrders(4, rules, expected);

  // Keep both paths fixed. The same target and row count cannot identify a rule.
  saveReport(2, buildReport);
  saveReport(3, reserveReport);
  const badReserve = singleWebsiteCheck(1, reserve);
  const badBuild = singleWebsiteCheck(1, build);
  checkBothOrders(1, rules, expected.with(5, badReserve).with(6, badBuild));

  saveReport(2);
  checkBothOrders(1, rules, expected.with(6, badBuild));
  saveReport(2, buildReport);
  saveReport(3);
  checkBothOrders(1, rules, expected.with(5, badReserve));

  // Even the right build report must be skipped if its last input is stale.
  saveReport(2);
  const stale = structuredClone(buildReport);
  stale.results.at(-1).inputs.approved = 0;
  saveReport(3, stale);
  assert.deepEqual(singleWebsiteCheck(1, build), badBuild);
  checkBothOrders(1, rules, expected.with(6, badBuild));
  saveReport(3);
  checkBothOrders(4, rules, expected);
});

test("eight reports keep the other cart and pending failures visible with a stale cart and missing Reserve", () => {
  const { rules, expected, offline, browser, reserve, saveReport } = eightReportsWithFailures();
  for (const [index, report] of [[0, offline], [4, browser]]) {
    const cart = rules[index];
    const saveCart = data => writeFileSync(cart[2], JSON.stringify(data));
    const stale = structuredClone(report);
    stale.results.at(-1).inputs.price = 54321;
    saveCart(stale);
    rmSync(reserve[2]);
    const invalid = singleWebsiteCheck(1, cart);
    const missing = expected.with(5, singleWebsiteCheck(1, reserve));
    checkBothOrders(1, rules, missing.with(index, invalid));

    // Restore each file on its own before restoring both at the same paths.
    saveCart(report);
    checkBothOrders(1, rules, missing);
    saveCart(stale);
    saveReport(2);
    checkBothOrders(1, rules, expected.with(index, invalid));
    saveCart(report);
    checkBothOrders(4, rules, expected);
  }
});

test("validate all group options first and isolate unreadable or unsupported rules", () => {
  assert.deepEqual(run(0, "room.blastospec", "--json"), run(0, "room.blastospec"));
  const eight = Array.from({ length: 8 }, () => ["room.blastospec"]);
  assert.equal(together(0, ...eight).length, 8);
  const first = ["room.blastospec", "--also"];
  for (const rest of [
    [], ["--also", "room.blastospec"], ["room.blastospec", "--plan"], ["room.blastospec", "--against", "shop.blastospec"],
    ["room.blastospec", "--proposal", "room-proposal.json"], ["room.blastospec", "--compare", "old", "a", "new", "b"],
    ["room.blastospec", "--results", "room-results.json"], ["room.blastospec", "--target", "python"],
    ["room.blastospec", "--json", "--also", "room.blastospec", "--json"],
    [...Array(7).fill(first).flat(), "room.blastospec"],
  ]) {
    assert.equal(run(1, ...first, ...rest).checks, undefined);
  }
  const bad = read("room.blastospec");
  bad.examples[0].id = "private-id";
  bad.examples[1].expected = 6;
  const checks = together(1, ["class-flow.blastospec"], [write(bad)], ["missing-private.json"], ["room.blastospec"]);
  for (const item of checks.slice(0, 3)) {
    assert.equal(item.file, "invalid");
    assert.equal(item.report, "skipped");
    assert.deepEqual(item.skipped, []);
  }
  assert.deepEqual(checks[3].skipped, ["start", "two"]);
});

test("a changed count with the same ID and answer invalidates the old measurement", () => {
  const room = read("room.blastospec");
  room.examples[1].inputs.guests = 3;
  const file = write(room, "changed.json");
  const args = [file, "--results", "room-results-v2.json", ...target];
  assert.equal(run(1, ...args).message,
    "Different inputs for example two. Report used guests=2, spec requires guests=3.");
  assert.deepEqual(run(3, ...args, "--against", "room.blastospec").changes,
    ["Changed example two from (guests=2 → 3) to (guests=3 → 3)."]);
  // A new measurement for 3 guests is valid evidence, but disagrees with 3 seats.
  const fresh = measure(run(0, file, "--plan"));
  assert.deepEqual(run(4, file, "--results", write(fresh), ...target),
    { state: "mismatch", target: "python", failed: ["two"] });
});

test("swapping cart arguments keeps the total but exposes both stale inputs", () => {
  const report = measure(run(0, "cart.blastospec", "--plan"));
  const row = report.results.find(result => result.id === "three");
  assert.equal(row.actual, 15);
  row.inputs = { quantity: 5, price: 3 };
  const check = () => run(1, "cart.blastospec", "--results", write(report), ...target);
  assert.equal(check().message, "Different inputs for example three. " +
    "Report used price=3, spec requires price=5. Report used quantity=5, spec requires quantity=3.");
  row.inputs.price = "untrusted text";
  assert.doesNotMatch(check().message, /untrusted text/);
});

test("pin the target and require the complete interface and exact arguments", () => {
  const [start, two] = measured.results;
  const args = ["room.blastospec", ...target, "--results"];
  for (const change of [
    { version: 1 }, { operation: "other" }, { revision: 2 }, { target: "native" }, { target: undefined },
    { inputs: { guests: { min: 0, max: 4 } } }, { output: { min: 0, max: 6 } },
    { results: [two, two] }, { results: [start] }, { results: [start, { ...two, inputs: { count: 2 } }] },
    { results: [start, { ...two, inputs: { guests: 2, extra: 0 } }] },
    { results: [start, { ...two, inputs: undefined }] }, { results: [start, { ...two, actual: 6 }] },
    { results: [start, { ...two, expected: 3 }] }, { command: "invalid" },
  ]) run(1, ...args, write({ ...measured, ...change }));
  run(1, ...args, "room-results.json");
  run(1, "room.blastospec", "--results", "room-results-v2.json");
  run(1, ...args, "room-results-v2.json", ...target);
  run(1, ...args, "room-results-v2.json", "--plan");
  run(1, "room.blastospec", ...target);
  run(1, "room.blastospec", "--plan", "--proposal", "room-proposal.json");
  run(1, "room.blastospec", "--plan", "--plan");
});

test("a missing price cannot stand in for a known zero", () => {
  const report = measure(run(0, "cart.blastospec", "--plan"));
  const free = report.results.find(row => row.id === "free");
  assert.equal(free.actual, 0);
  for (const actual of [null, undefined]) {
    free.actual = actual;
    run(1, "cart.blastospec", "--results", write(report), ...target);
  }
});

test("unit changes need review even when the same numbers come back in a different order", () => {
  const cart = read("cart.blastospec");
  const report = measure(run(0, "cart.blastospec", "--plan"));
  report.results.reverse();
  report.results[0].inputs = { quantity: 3, price: 0 };
  report.inputs = { quantity: report.inputs.quantity, price: report.inputs.price };
  const args = ["--results", write(report, "cart-results.json"), ...target];
  run(0, "cart.blastospec", ...args);
  run(1, "cart.blastospec", "--results", write({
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
  const review = run(3, candidate, "--against", "cart.blastospec", ...args);
  assert.deepEqual(review.changes, [
    "Changed input price from 0 through 65535 cents to 0 through 65535 dollars.",
    "Changed output from 0 through 4294967295 cents to 0 through 4294967295 dollars.",
  ]);
});

test("a baseline conflict exposes no answers in plans or drafts and never edits files", () => {
  const room = read("room.blastospec");
  room.examples[1].expected = 4;
  const candidate = write(room, "candidate.json");
  const baseline = write(read("room.blastospec"), "baseline.json");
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
  const plan = run(0, "room.blastospec", "--plan");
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
  const { operation, revision, inputs, output } = read("catalog.blastospec");
  const plan = run(0, "catalog.blastospec", "--plan");
  const cases = ["item-1", "item-2", "item-3"].map((id, i) => ({ id, inputs: { item: i + 1 } }));
  assert.deepEqual(plan, { version: 3, operation, revision, inputs, output, cases });
  const report = measure(plan);
  assert.deepEqual(report, read("catalog-results.json"));
  assert.deepEqual(report.results.map(row => row.actual), [500, 0, { missing: true }]);
  const check = code => run(code, "catalog.blastospec", ...target, "--results", write(report));
  assert.deepEqual(check(0), { state: "examples-match", target: "python", examples: 3 });
  const [, free, unknown] = report.results;
  [free.actual, unknown.actual] = [unknown.actual, free.actual];
  assert.deepEqual(check(4), { state: "mismatch", target: "python", failed: ["item-2", "item-3"] });
});

test("only an explicit missing marker can represent an absent price", () => {
  const catalog = read("catalog.blastospec");
  const report = measure(run(0, "catalog.blastospec", "--plan"));
  for (const bad of [undefined, null, {}, { missing: false }, { missing: 1 }, { missing: true, value: 0 }]) {
    catalog.examples[2].expected = bad;
    report.results[2].actual = bad;
    run(1, write(catalog));
    run(1, "catalog.blastospec", ...target, "--results", write(report));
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
  const catalog = read("catalog.blastospec");
  const { inputs, output } = catalog;
  const plan = run(0, "catalog.blastospec", "--plan");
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
    run(1, "catalog.blastospec", ...target, "--results", write({ ...report, ...change }));
  }
  run(1, "catalog.blastospec", "--results", write(report));
});

test("a baseline change from missing to free remains visible even with a matching report", () => {
  const candidate = read("catalog.blastospec");
  const args = ["--against", "catalog.blastospec"];
  candidate.examples.reverse();
  run(0, write(candidate), ...args);
  candidate.examples[0].expected = 0;
  const report = read("catalog-results.json");
  report.results[2].actual = 0;
  const check = ["--results", write(report, "fallback.json"), ...target];
  assert.deepEqual(run(4, "catalog.blastospec", ...check).failed, ["item-3"]);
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
  const { version, operation, revision } = read("catalog.blastospec");
  const repeated = { version, operation, revision, scenario: "again", inputs: { item: 3 },
    question: "What should item 3 cost?" };
  run(1, "catalog.blastospec", "--proposal", write(repeated));
  assert.deepEqual(run(3, "shop.blastospec", "--proposal", "rounding-proposal.json"),
    { state: "review-needed", scenario: "rounding", changes: [] });
  run(1, "shop.blastospec", "--results", "rounding-proposal.json");
});

test("a migration checks two independent lookups including the latest zero price", () => {
  const plan = run(0, "catalog.blastospec", "--plan");
  const sqlite = measure(plan, 0, "--sqlite");
  const python = measure(plan);
  assert.equal(sqlite.target, "sqlite");
  assert.deepEqual(sqlite.results.map(row => row.actual), [500, 0, { missing: true }]);
  sqlite.results.reverse();
  const source = write(sqlite, "sqlite.json");
  const candidate = write(python, "python.json");
  const args = ["--compare", "sqlite", source, "python", candidate];
  assert.deepEqual(run(0, "catalog.blastospec", ...args),
    { state: "examples-match", sourceTarget: "sqlite", candidateTarget: "python", examples: 3 });
  for (const bad of [run(0, "room.blastospec", "--plan"), { ...plan, revision: 2 },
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
  assert.deepEqual(run(4, "catalog.blastospec", ...args).mismatches, [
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
  assert.deepEqual(run(4, "room.blastospec", ...pair).mismatches, [
    { id: "two", inputs: { guests: 2 }, expected: 3, source: 4, candidate: 3 },
  ]);
  const stale = structuredClone(measured);
  stale.results[1].inputs.guests = 3;
  const invalid = run(1, "room.blastospec", ...pair.slice(0, -1), write(stale));
  assert.deepEqual(Object.keys(invalid).sort(), ["message", "state"]);
  assert.match(invalid.message, /Different inputs/);
  for (const args of [
    pair.slice(0, -1), [...pair, "--plan"], [...pair, "--target", "python"],
    [...pair, "--results", "room-results-v2.json"], [...pair, ...pair],
    ["--compare", "python", source, "legacy", "room-results-v2.json"],
    ["--compare", "legacy", source, "legacy", source],
    ["--compare", "legacy", source, "python", "room-results.json"],
  ]) run(1, "room.blastospec", ...args);
  assert.equal(run(3, "room-candidate.json", "--against", "room.blastospec", ...pair).state, "review-needed");
});

function measureJavaScript(plan, status = 0) {
  const result = spawnSync(process.execPath, ["workflow-runner.mjs", write(plan, "plan.json")], {
    cwd: here, encoding: "utf8", timeout: 5000,
  });
  if (result.error) throw result.error;
  assert.equal(result.status, status, result.stderr + result.stdout);
  if (status) assert.equal(result.stdout, "");
  else return JSON.parse(result.stdout);
}

test("Python and JavaScript agree on the initial state and every class and cart step", () => {
  for (const file of ["class-flow.blastospec", "cart-flow.blastospec"]) {
    const plan = run(0, file, "--plan");
    const source = measure(plan);
    const candidate = measureJavaScript(plan);
    assert.deepEqual(candidate.results, source.results);
    const python = write(source, "python.json");
    const javascript = write(candidate, "javascript.json");
    run(0, file, "--results", python, "--target", "python");
    run(0, file, "--results", javascript, "--target", "javascript");
    run(0, file, "--compare", "python", python, "javascript", javascript);
  }
});

test("both runners reject stale plans and leave no partial report after a bad final step", () => {
  const room = run(0, "class-flow.blastospec", "--plan");
  const cart = run(0, "cart-flow.blastospec", "--plan");
  function reject(plan) {
    measure(plan, 1);
    measureJavaScript(plan, 1);
  }
  const first = room.cases[0];
  for (const change of [
    { revision: 2 }, { version: 3 }, { operation: "other" }, { target: "python" },
    { state: { guests: { ...room.state.guests, max: 6 } } },
    { actions: { ...room.actions, skip: {} } }, { output: { ...room.output, unit: "people" } },
    { cases: [first, first] }, { cases: [{ ...first, initial: { guests: false } }] },
    { cases: [{ ...first, steps: [] }] },
    { cases: [{ ...first, steps: Array(33).fill({ action: "reset", inputs: {} }) }] },
  ]) reject({ ...room, ...change });
  measure(room, 1, "--sqlite");

  for (const last of [
    { action: "undo", inputs: {} }, { action: "check-in", inputs: { count: 1 } },
    { action: "reset", inputs: {}, expected: 5 }, { action: "unknown", inputs: {} },
  ]) {
    const steps = [{ action: "reset", inputs: {} }, last];
    reject({ ...room, cases: [first, { id: "late", initial: { guests: 2 }, steps }] });
  }
  const initial = { price: 500, quantity: 8 };
  for (const [action, count] of [["add", 0], ["add", 2], ["add", true], ["remove", 10]]) {
    const steps = [{ action: "add", inputs: { count: 1 } }, { action, inputs: { count } }];
    reject({ ...cart, cases: [{ id: "late", initial, steps }] });
  }
});

test("workflow ranges and named action arguments apply at every step", () => {
  const cart = read("cart-flow.blastospec");
  const { state, actions, output } = cart;
  const [mugs] = cart.examples;
  const [add] = mugs.steps;
  const many = Object.fromEntries(Array.from({ length: 17 }, (_, i) => ["arg" + i, actions.add.count]));
  for (const change of [
    { state: {} }, { actions: {} }, { actions: { ...actions, extra: many } },
    { actions: { ...actions, ...Object.fromEntries(Object.keys(many).map(name => [name, {}])) } },
    { state: { ...state, price: { ...state.price, unit: undefined } } },
    { output: { ...output, unit: "bad unit" } }, { output: { ...output, max: 4294967296 } },
    { actions: { ...actions, add: { count: { ...actions.add.count, min: 11 } } } },
    { actions: { ...actions, add: { count: { min: 1, max: 10 } } } },
    { actions: { ...actions, extra: { "bad name": actions.add.count } } },
    { examples: [{ ...mugs, initial: { price: 1001, quantity: 0 } }] },
    { examples: [{ ...mugs, expected: 10001 }] },
  ]) run(1, write({ ...cart, ...change }));
  for (const change of [
    { inputs: { amount: 3 } }, { inputs: { count: 3, extra: 1 } },
    { inputs: { count: 0 } }, { inputs: { count: 11 } }, { action: "other" },
    { state: { price: 500 } }, { state: { price: 500, quantity: 11 } }, { expected: 10001 },
  ]) run(1, write({ ...cart, examples: [{ ...mugs, steps: [{ ...add, ...change }] }] }));
  const { version, operation, revision } = cart;
  run(1, "cart-flow.blastospec", "--proposal", write({ ...read("proposal.json"), version, operation, revision }));
});

test("workflow limits include 16 distinct cases and 32 steps per case", () => {
  const room = read("class-flow.blastospec");
  const [morning, restart] = room.examples;
  const reset = morning.steps.at(-1);
  const cases = Array.from({ length: 17 }, (_, i) => ({
    ...morning, id: "repeat-" + i, steps: Array(i + 1).fill(reset),
  }));
  const file = examples => write({ ...room, examples });
  run(0, file(cases.slice(0, 16)));
  run(0, file([{ ...morning, steps: Array(32).fill(reset) }]));
  for (const examples of [
    [], cases, [{ ...morning, steps: [] }], [{ ...morning, steps: Array(33).fill(reset) }],
    [morning, { ...restart, id: morning.id }], [morning, { ...morning, id: "again" }],
  ]) run(1, file(examples));
});

test("changing answers or state cannot disguise duplicate workflow paths", () => {
  const cart = read("cart-flow.blastospec");
  const [mugs] = cart.examples;
  const copy = { ...mugs, id: "copy", initial: { quantity: 0, price: 500 } };
  for (const change of [{ expected: 999 }, { state: { price: 500, quantity: 1 } }]) {
    const steps = structuredClone(mugs.steps);
    Object.assign(steps.at(-1), change);
    run(1, write({ ...cart, examples: [mugs, { ...copy, steps }] }));
  }
});

test("workflow review ignores case and key order but protects the steps and rules", () => {
  const cart = read("cart-flow.blastospec");
  cart.examples.reverse();
  cart.state = { quantity: cart.state.quantity, price: cart.state.price };
  cart.examples[0].initial = { quantity: 1, price: 0 };
  run(0, write(cart), "--against", "cart-flow.blastospec");
  function review(candidate, baseline) {
    const args = [candidate, "--against", baseline];
    assert.ok(run(3, ...args).changes.length);
    assert.deepEqual(run(3, ...args, "--plan"), { state: "review-needed" });
  }
  for (const change of [
    { expected: 1 }, { state: { price: 0, quantity: 4 } },
    { inputs: { count: 3 } }, { action: "remove" },
  ]) {
    const edit = structuredClone(cart);
    Object.assign(edit.examples[0].steps[0], change);
    review(write(edit), "cart-flow.blastospec");
  }
  cart.examples[0].rule = "Changed rule.";
  review(write(cart), "cart-flow.blastospec");
  review("room.blastospec", "class-flow.blastospec");
  review("class-flow.blastospec", "room.blastospec");
});

test("shared steps must agree before scenarios branch or stop", () => {
  const room = read("class-flow.blastospec");
  const morning = room.examples[0];
  const short = { ...morning, id: "short", steps: morning.steps.slice(0, 1) };
  const file = row => write({ ...room, examples: [morning, row] });
  run(0, file(short));
  run(0, file({ ...short, steps: [...short.steps, morning.steps.at(-1)] }));
  run(1, file({ ...short, expected: 4 }));
  for (const change of [{ expected: 1 }, { state: { guests: 2 } }]) {
    run(1, file({ ...short, steps: [{ ...short.steps[0], ...change }] }));
  }
});

test("plans contain only starting values and calls, never rules or observations", () => {
  const { version, operation, revision, state, actions, output, examples } = read("class-flow.blastospec");
  const plan = run(0, "class-flow.blastospec", "--plan");
  assert.deepEqual(plan, { version, operation, revision, state, actions, output,
    cases: examples.map(({ id, initial, steps }) =>
      ({ id, initial, steps: steps.map(({ action, inputs }) => ({ action, inputs })) })),
  });
  const [first] = plan.cases;
  plan.cases.push({ ...first, id: "again" });
  measure(plan, 1);
  measureJavaScript(plan, 1);
});

test("a broken undo is visible even when the final reset succeeds", () => {
  const file = "class-flow.blastospec";
  const plan = run(0, file, "--plan");
  const source = measure(plan);
  const candidate = measureJavaScript(plan);
  const before = write(source, "before.json");
  const pair = ["--compare", "python", before, "javascript"];
  const undo = candidate.results[0].steps[2];
  // Simulate ignoring the undo. Both implementations still end at five seats.
  undo.state.guests = 2;
  undo.actual = 3;
  const correct = { state: { guests: 1 }, output: 4 };
  const broken = { state: { guests: 2 }, output: 3 };
  const change = { id: "morning", step: 3, action: "undo", inputs: {}, expected: correct };
  const after = write(candidate, "after.json");
  assert.deepEqual(run(4, file, ...pair, after).mismatches, [{ ...change, source: correct, candidate: broken }]);
  assert.deepEqual(run(4, file, "--results", after, "--target", "javascript").mismatches,
    [{ ...change, actual: broken }]);
  source.results[0].steps[2] = undo;
  write(source, "before.json");
  assert.deepEqual(run(4, file, ...pair, after).mismatches, [{ ...change, source: broken, candidate: broken }]);
  assert.deepEqual(run(4, file, ...pair, write(measureJavaScript(plan))).mismatches,
    [{ ...change, source: broken, candidate: correct }]);
  candidate.results[1].steps[1].action = "reset";
  assert.equal(run(1, file, ...pair, write(candidate)).mismatches, undefined);

  // A matching edit to the decisions cannot approve the broken implementation.
  const edit = read(file);
  Object.assign(edit.examples[0].steps[2], { state: broken.state, expected: broken.output });
  const proposed = write(edit);
  run(0, proposed, ...pair, after);
  assert.deepEqual(run(3, proposed, "--against", file, ...pair, after).changes,
    ["Changed morning step 3 from undo() → guests=1, output 4 to undo() → guests=2, output 3."]);
});

test("initial output and intermediate state matter even when the final price is right", () => {
  const file = "cart-flow.blastospec";
  const report = measure(run(0, file, "--plan"));
  report.results.reverse();
  run(0, file, "--results", write(report), "--target", "python");
  report.results[0].steps[0].state.quantity = 1;
  report.results[1].actual = 500;
  const reply = run(4, file, "--results", write(report), "--target", "python");
  assert.deepEqual(reply.mismatches, [
    { id: "mugs", step: 0, expected: { state: { price: 500, quantity: 0 }, output: 0 },
      actual: { state: { price: 500, quantity: 0 }, output: 500 } },
    { id: "samples", step: 1, action: "add", inputs: { count: 2 },
      expected: { state: { price: 0, quantity: 3 }, output: 0 },
      actual: { state: { price: 0, quantity: 1 }, output: 0 } },
  ]);
});

test("stale or incomplete workflow reports are invalid even with the right final answer", () => {
  const file = "cart-flow.blastospec";
  const report = measure(run(0, file, "--plan"));
  const [first, last] = report.results;
  const [add, remove, clear] = first.steps;
  function invalid(change) {
    run(1, file, "--results", write({ ...report, ...change }), "--target", "python");
  }
  run(1, file, "--results", write(report));
  for (const change of [
    { version: 3 }, { revision: 2 }, { operation: "other" }, { target: "javascript" },
    { output: { ...report.output, unit: "dollars" } }, { state: {} }, { actions: {} },
    { results: [first] }, { results: [first, first] }, { results: [first, last, first] },
  ]) invalid(change);
  for (const change of [
    { id: "other" }, { initial: { price: 200, quantity: 0 } }, { actual: null },
    { steps: [remove, add, clear] }, { steps: [add, clear] }, { steps: [...first.steps, clear] },
  ]) invalid({ results: [{ ...first, ...change }, last] });
  for (const change of [
    { action: "clear" }, { inputs: { count: 2 } }, { expected: 1500 }, { actual: true },
    { state: { quantity: 3 } }, { state: { price: 500, quantity: 11 } }, { actual: 10001 },
  ]) invalid({ results: [{ ...first, steps: [{ ...add, ...change }, remove, clear] }, last] });
});
