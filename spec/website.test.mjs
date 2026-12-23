import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, linkSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { agreedSummary } from "./check-website.mjs";
import { checkRiders } from "./check-riders.mjs";
import cart from "./website/cart-results.json" with { type: "json" };
import greeting from "./website/greeting-results.json" with { type: "json" };
const cartSpec = JSON.parse(readFileSync(new URL("./website/cart.blastospec", import.meta.url)));

const root = fileURLToPath(new URL("../", import.meta.url));
const checker = resolve(process.env.BLASTO_SPEC_TEST_CLI || "target/release/blasto");
const tmp = mkdtempSync(join(tmpdir(), "spec website-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
const cartPath = "spec/website/cart-results.json";
const greetingPath = "spec/website/greeting-results.json";
const both = ["--cart", cartPath, "--greeting", greetingPath];
const cartIds = ["three", "empty", "free", "four"];
const greetingIds = ["visit", "override", "post", "head"];

function run(code, command, ...args) {
  const result = spawnSync(command, args, {
    cwd: root, encoding: "utf8", timeout: 10000,
    env: { ...process.env, BLASTO_SPEC_TEST_CLI: checker },
  });
  if (result.error) throw result.error;
  assert.equal(result.status, code, result.stderr + result.stdout);
  assert.equal(result.stderr, "");
  return JSON.parse(result.stdout);
}

function group(code, ...args) {
  const reference = run(code, process.execPath, "spec/check-website.mjs", ...args);
  const rules = [
    ["cart", "website.cart.total.v1", "blasto-browser"],
    ["greeting", "website.greeting.status.v1", "blasto-worker"],
  ];
  const states = { 0: args.length ? "examples-match" : "valid", 1: "invalid", 2: "partial", 4: "mismatch" };
  for (const order of [rules, [...rules].reverse()]) {
    const inputs = order.map(([name, , target]) => {
      const file = ["spec/website/" + name + ".blastospec"];
      const index = args.indexOf("--" + name);
      if (index >= 0) file.push("--results", args[index + 1], "--target", target);
      return file;
    });
    const command = [...inputs[0], "--also", ...inputs[1]];
    const paired = run(code, checker, "spec", "check", ...command);
    assert.deepEqual(run(code, process.execPath, "spec/check.mjs", ...command), paired);
    assert.equal(paired.state, states[code]);
    assert.equal(paired.version, 1);
    assert.equal(paired.checks.length, 2);
    for (const [index, [name, operation]] of order.entries()) {
      // The helper always names a target. The CLI only gets one with a report.
      const expected = { ...reference[name] };
      if (expected.report === "skipped") delete expected.target;
      assert.deepEqual(paired.checks[index], { operation, revision: 1, ...expected });
    }
  }
  return reference;
}

function save(name, report) {
  const file = join(tmp, name + ".json");
  writeFileSync(file, JSON.stringify(report));
  return file;
}

test("valid website files alone leave all eight examples unchecked", () => {
  const files = group(0);
  for (const [name, ids] of [["cart", cartIds], ["greeting", greetingIds]]) {
    const single = run(0, checker, "spec", "check", "spec/website/" + name + ".blastospec");
    assert.equal(files[name].file, single.state);
    assert.equal(single.examples, ids.length);
    assert.equal(files[name].report, "skipped");
    assert.deepEqual(files[name].skipped, ids);
    assert.deepEqual(files[name].passed, []);
    assert.deepEqual(files[name].failed, []);
  }
});

test("the same website reports agree alone, together and with one report omitted", () => {
  const all = group(0, ...both);
  for (const [name, file, target, ids] of [
    ["cart", cartPath, "blasto-browser", cartIds],
    ["greeting", greetingPath, "blasto-worker", greetingIds],
  ]) {
    const single = run(0, checker, "spec", "check", "spec/website/" + name + ".blastospec",
      "--results", file, "--target", target);
    assert.deepEqual(all[name], {
      target, file: "valid", report: single.state, passed: ids, failed: [], skipped: [],
    });
    assert.equal(all[name].passed.length, single.examples);
    const partial = group(2, "--" + name, file);
    assert.deepEqual(partial[name], all[name]);
    const other = name === "cart" ? "greeting" : "cart";
    assert.deepEqual(partial[other].skipped, all[other].passed);
  }
});

test("both mismatches survive grouping and an invalid report never earns a pass", () => {
  const badCart = structuredClone(cart);
  badCart.results[2].actual = 1;
  const badGreeting = structuredClone(greeting);
  badGreeting.results[1].actual = 200;
  const a = save("wrong total", badCart);
  const b = save("wrong status", badGreeting);
  const all = group(4, "--greeting", b, "--cart", a);
  assert.deepEqual(group(4, "--cart", a).cart, all.cart);
  for (const [name, file, target] of [["cart", a, "blasto-browser"], ["greeting", b, "blasto-worker"]]) {
    const single = run(4, checker, "spec", "check", "spec/website/" + name + ".blastospec",
      "--results", file, "--target", target);
    assert.equal(all[name].report, single.state);
    assert.deepEqual(all[name].failed, single.failed);
    assert.deepEqual(all[name].skipped, []);
  }
  assert.deepEqual(all.cart.passed, ["three", "empty", "four"]);
  assert.deepEqual(all.greeting.passed, ["visit", "post", "head"]);

  const stale = structuredClone(cart);
  stale.results[1].inputs.price = 54321;
  for (const report of [stale, { ...cart, target: "blasto-worker" }, { ...cart, command: "ignored" }]) {
    const result = group(1, "--cart", save("invalid", report), "--greeting", b);
    assert.doesNotMatch(JSON.stringify(result), /54321|ignored|\.json/);
    assert.equal(result.cart.report, "invalid");
    assert.deepEqual(result.cart.passed, []);
    assert.deepEqual(result.cart.skipped, cartIds);
    assert.deepEqual(result.greeting, all.greeting);
  }
});

test("one broken website file leaves the other check intact", () => {
  const script = join(tmp, "spec/check-website.mjs");
  mkdirSync(join(tmp, "spec"));
  mkdirSync(join(tmp, "spec/website"), { recursive: true });
  copyFileSync(join(root, "spec/check-website.mjs"), script);
  copyFileSync(join(root, "spec/data.mjs"), join(tmp, "spec/data.mjs"));
  copyFileSync(join(root, "spec/website/greeting.blastospec"), join(tmp, "spec/website/greeting.blastospec"));
  writeFileSync(join(tmp, "spec/website/cart.blastospec"), "{");
  const result = run(1, process.execPath, script, ...both);
  assert.equal(result.cart.file, "invalid");
  assert.equal(result.cart.report, "skipped");
  assert.deepEqual(result.greeting.passed, greetingIds);
  const pair = run(1, checker, "spec", "check", join(tmp, "spec/website/cart.blastospec"),
    "--results", cartPath, "--target", "blasto-browser", "--also", "spec/website/greeting.blastospec",
    "--results", greetingPath, "--target", "blasto-worker");
  assert.equal(pair.checks[0].file, "invalid");
  assert.equal(pair.checks[0].report, "skipped");
  assert.deepEqual(pair.checks[1].passed, result.greeting.passed);

  const bad = structuredClone(cartSpec);
  bad.examples[0].id = "private-id";
  bad.examples[0].expected = "private-answer";
  writeFileSync(join(tmp, "spec/website/cart.blastospec"), JSON.stringify(bad));
  const redacted = run(1, process.execPath, script, ...both);
  assert.doesNotMatch(JSON.stringify(redacted), /private/);
  assert.deepEqual(redacted, result);
});

test("reordering observations keeps all failures and invalidates the whole report on a late error", () => {
  const data = structuredClone(cart);
  data.results.reverse();
  const file = save("reordered", data);
  assert.deepEqual(group(0, "--cart", file, "--greeting", greetingPath).cart.passed, cartIds);
  data.results[0].actual = 20;
  data.results[2].actual = 8;
  const mismatch = group(4, "--cart", save("two failures", data));
  assert.deepEqual(mismatch.cart.failed, ["empty", "four"]);
  data.results[3].inputs.price = "private";
  const invalid = group(1, "--cart", save("late error", data));
  assert.deepEqual(invalid.cart.failed, []);
  assert.deepEqual(invalid.cart.skipped, cartIds);
});

function replay(code, folder, ...options) {
  const result = run(code, process.execPath, "spec/check-website.mjs", "--reports", folder, ...options);
  assert.doesNotMatch(JSON.stringify(result), /private|54321|87654|\.json|inputs|actual|expected/);
  return result;
}

test("a saved pair checks eight examples and leaves the eleven restaurant examples visible", () => {
  const folder = mkdtempSync(join(tmp, "private reports "));
  const check = code => replay(code, folder);
  const a = join(folder, "cart-results.json");
  const b = join(folder, "greeting-results.json");
  copyFileSync(join(root, cartPath), a);
  const missing = check(1);
  assert.equal(missing.state, "invalid");
  assert.deepEqual(missing.checks[0].passed, cartIds);
  assert.equal(missing.checks[1].report, "invalid");
  assert.deepEqual(missing.checks[1].skipped, greetingIds);
  copyFileSync(join(root, greetingPath), b);
  const pair = check(2);
  assert.equal(pair.state, "partial");
  assert.deepEqual(pair.checks.map(item => item.passed), [cartIds, greetingIds, [], [], []]);
  assert.deepEqual(pair.checks.map(item => item.skipped), [[], [],
    ["missing", "removed", "unchecked", "ready"], ["suggested", "disconnected", "pending", "approved"],
    ["none", "one", "two"]]);
  assert.deepEqual(pair, replay(2, "spec/website"));

  const wrong = structuredClone(greeting);
  wrong.results[1].actual = 200;
  writeFileSync(b, JSON.stringify(wrong));
  const failure = check(4);
  assert.equal(failure.state, "mismatch");
  assert.deepEqual(failure.checks[1].failed, ["override"]);
  const stale = structuredClone(cart);
  stale.results[0].actual = 87654;
  stale.results.at(-1).inputs.price = 54321;
  for (const data of [stale, { ...cart, revision: 2 }, { ...cart, target: "private" }, greeting]) {
    writeFileSync(a, JSON.stringify(data));
    const invalid = check(1);
    assert.equal(invalid.state, "invalid");
    assert.equal(invalid.checks[0].report, "invalid");
    assert.deepEqual(invalid.checks[0].passed, []);
    assert.deepEqual(invalid.checks[0].failed, []);
    assert.deepEqual(invalid.checks[0].skipped, cartIds);
    assert.deepEqual(invalid.checks.slice(1), failure.checks.slice(1));
  }
});

test("tour replay selects one target and keeps failures visible beside invalid reports", () => {
  const folder = mkdtempSync(join(tmp, "private tour "));
  copyFileSync(join(root, cartPath), join(folder, "cart-results.json"));
  copyFileSync(join(root, greetingPath), join(folder, "greeting-results.json"));
  const pair = replay(2, folder);
  const ids = ["one-guide", "two-guides", "guests-only"];
  for (const target of ["blasto-native", "blasto-wasi"]) {
    const check = code => replay(code, folder, "--tour", target);
    const missing = check(1);
    assert.equal(missing.state, "invalid");
    assert.deepEqual(missing.checks.slice(0, 2), pair.checks.slice(0, 2));
    assert.deepEqual(missing.checks[2].skipped, ids);
    const file = "tour-" + target + ".blastospec";
    const path = join(folder, file);
    copyFileSync(join(root, "spec/website", file), path);
    const all = check(0);
    assert.deepEqual(all, replay(0, "spec/website", "--tour", target));
    assert.equal(all.state, "examples-match");
    assert.deepEqual(all.checks.map(item => item.passed), [cartIds, greetingIds, ids]);
    assert.equal(all.checks[2].target, target);
    assert.equal(all.checks[2].operation, "website.tour.seats.v1");

    const report = JSON.parse(readFileSync(path, "utf8"));
    report.results[0].actual = 3;
    writeFileSync(path, JSON.stringify(report));
    const wrong = check(4);
    assert.equal(wrong.state, "mismatch");
    assert.deepEqual(wrong.checks[2].failed, ["one-guide"]);
    const badCart = structuredClone(cart);
    badCart.results[0].actual = 87654;
    badCart.results.at(-1).inputs.price = 54321;
    writeFileSync(join(folder, "cart-results.json"), JSON.stringify(badCart));
    const stale = check(1);
    assert.deepEqual(stale.checks[0].skipped, cartIds);
    assert.deepEqual(stale.checks.slice(1), wrong.checks.slice(1));
    copyFileSync(join(root, cartPath), join(folder, "cart-results.json"));

    const other = target === "blasto-native" ? "blasto-wasi" : "blasto-native";
    const unknown = structuredClone(report);
    unknown.results.at(-1).id = "private-id";
    for (const invalid of [unknown, { ...report, target: other }, { ...report, revision: 2 },
      { ...report, command: "private" }, { ...report, results: report.results.slice(1) }, greeting]) {
      writeFileSync(path, JSON.stringify(invalid));
      assert.deepEqual(check(1), missing);
    }
    assert.deepEqual(replay(2, folder), pair);
  }
});

test("tour replay checks both builds with a single cart and greeting", () => {
  const folder = mkdtempSync(join(tmp, "private tours "));
  const check = code => replay(code, folder, "--tour", "both");
  const native = "tour-blasto-native.blastospec";
  const wasi = "tour-blasto-wasi.blastospec";
  for (const file of ["cart-results.json", "greeting-results.json", native, wasi]) {
    copyFileSync(join(root, "spec/website", file), join(folder, file));
  }
  const matches = check(0);
  assert.equal(matches.state, "examples-match");
  const nativeOnly = replay(0, folder, "--tour", "blasto-native");
  const wasiOnly = replay(0, folder, "--tour", "blasto-wasi");
  assert.deepEqual(matches.checks, [...nativeOnly.checks, wasiOnly.checks[2]]);

  const seats = JSON.parse(readFileSync(join(folder, wasi), "utf8"));
  seats.results.find(row => row.id === "one-guide").actual = 3;
  writeFileSync(join(folder, wasi), JSON.stringify(seats));
  const wrong = check(4);
  assert.equal(wrong.state, "mismatch");
  assert.deepEqual(wrong.checks.slice(0, 3), nativeOnly.checks);
  assert.equal(wrong.checks[3].target, "blasto-wasi");
  assert.deepEqual(wrong.checks[3].failed, ["one-guide"]);
  assert.deepEqual(wrong.checks[3], replay(4, folder, "--tour", "blasto-wasi").checks[2]);

  // Both builds are requested. A missing or mislabelled report cannot stand in for a pass.
  rmSync(join(folder, native));
  const missing = check(1);
  assert.equal(missing.state, "invalid");
  assert.deepEqual(missing.checks.slice(0, 2), nativeOnly.checks.slice(0, 2));
  assert.equal(missing.checks[2].target, "blasto-native");
  assert.equal(missing.checks[2].report, "invalid");
  assert.deepEqual(missing.checks[2].skipped, nativeOnly.checks[2].passed);
  assert.deepEqual(missing.checks[3], wrong.checks[3]);
  writeFileSync(join(folder, native), "{private");
  assert.deepEqual(check(1), missing);
  copyFileSync(join(folder, wasi), join(folder, native));
  assert.deepEqual(check(1), missing);
});

function compareTour(code, folder) {
  const result = run(code, process.execPath, "spec/check-website.mjs", "--compare-tour", folder);
  assert.equal(result.state, { 0: "examples-match", 1: "invalid", 4: "mismatch" }[code]);
  assert.doesNotMatch(JSON.stringify(result), /private|54321|87654|\.json|inputs|actual|expected/);
  return result;
}

test("tour comparison separates the same wrong count from two different mistakes", () => {
  const folder = mkdtempSync(join(tmp, "private tours "));
  const native = "tour-blasto-native.blastospec";
  const wasi = "tour-blasto-wasi.blastospec";
  const read = name => JSON.parse(readFileSync(join(root, "spec/website", name), "utf8"));
  const a = read(native);
  const b = read(wasi);
  b.results.reverse();
  const check = (code, sameFailure, different) => {
    writeFileSync(join(folder, native), JSON.stringify(a));
    writeFileSync(join(folder, wasi), JSON.stringify(b));
    const result = compareTour(code, folder);
    const group = replay(code, folder, "--tour", "both");
    assert.deepEqual(result, {
      state: group.state, native: group.checks[2], wasi: group.checks[3], sameFailure, different,
    });
  };
  for (const file of ["cart-results.json", "greeting-results.json"]) {
    copyFileSync(join(root, "spec/website", file), join(folder, file));
  }
  check(0, [], []);
  a.results[0].actual = 3;
  check(4, [], ["one-guide"]);
  b.results.at(-1).actual = 3;
  check(4, ["one-guide"], []);
  b.results.at(-1).actual = 2;
  check(4, [], ["one-guide"]);
  b.results.at(-1).actual = 4;
  b.results[1].actual = 5;
  check(4, [], ["one-guide", "two-guides"]);
  a.results[2].actual = b.results[0].actual = 1;
  check(4, ["guests-only"], ["one-guide", "two-guides"]);
});

test("the tour comparison keeps shared and separate failures when all four reports fail", () => {
  const folder = mkdtempSync(join(tmp, "private reports "));
  for (const [file, wrong] of [
    ["cart-results.json", { free: 1 }],
    ["greeting-results.json", { override: 200 }],
    ["tour-blasto-native.blastospec", { "one-guide": 3 }],
    ["tour-blasto-wasi.blastospec", { "one-guide": 3, "two-guides": 5 }],
  ]) {
    const report = JSON.parse(readFileSync(join(root, "spec/website", file), "utf8"));
    for (const [id, value] of Object.entries(wrong)) report.results.find(row => row.id === id).actual = value;
    writeFileSync(join(folder, file), JSON.stringify(report));
  }
  const all = replay(4, folder, "--tour", "both");
  assert.equal(all.state, "mismatch");
  assert.deepEqual(all.checks.map(row => row.failed), [
    ["free"], ["override"], ["one-guide"], ["one-guide", "two-guides"],
  ]);
  const [browser, worker, native, wasi] = all.checks;
  assert.deepEqual(compareTour(4, folder), {
    state: "mismatch", native, wasi, sameFailure: ["one-guide"], different: ["two-guides"],
  });

  // A wrong target stops the comparison but leaves all three other failures visible.
  copyFileSync(join(folder, "tour-blasto-native.blastospec"), join(folder, "tour-blasto-wasi.blastospec"));
  const invalid = replay(1, folder, "--tour", "both");
  assert.equal(invalid.state, "invalid");
  assert.deepEqual(invalid.checks.slice(0, 3), [browser, worker, native]);
  const skipped = invalid.checks[3];
  assert.equal(skipped.target, "blasto-wasi");
  assert.equal(skipped.report, "invalid");
  assert.deepEqual(skipped.skipped, ["one-guide", "two-guides", "guests-only"]);
  assert.deepEqual(compareTour(1, folder), { state: "invalid", native, wasi: skipped });
});

test("a missing greeting leaves both failed bookings visible and the tour counts comparable", () => {
  const folder = cartFolder(cart);
  const check = () => replay(1, folder, "--tour", "both");
  function saveTour(target, count) {
    const file = "tour-" + target + ".blastospec";
    const report = JSON.parse(readFileSync(join(root, "spec/website", file), "utf8"));
    report.results.find(row => row.id === "one-guide").actual = count;
    writeFileSync(join(folder, file), JSON.stringify(report));
  }
  saveTour("blasto-native", 3);
  saveTour("blasto-wasi", 3);
  const mixed = check();
  const [browser, worker, native, wasi] = mixed.checks;
  assert.equal(mixed.state, "invalid");
  assert.deepEqual(browser.passed, cartIds);
  assert.equal(worker.target, "blasto-worker");
  assert.equal(worker.report, "invalid");
  assert.deepEqual(worker.skipped, greetingIds);
  assert.deepEqual([native.target, wasi.target], ["blasto-native", "blasto-wasi"]);
  for (const trip of [native, wasi]) {
    assert.equal(trip.report, "mismatch");
    assert.deepEqual(trip.failed, ["one-guide"]);
    assert.deepEqual(trip.passed, ["two-guides", "guests-only"]);
  }
  assert.deepEqual(compareTour(4, folder), {
    state: "mismatch", native, wasi, sameFailure: ["one-guide"], different: [],
  });

  // The same IDs fail even when the two wrong counts differ.
  saveTour("blasto-wasi", 2);
  assert.deepEqual(check(), mixed);
  assert.deepEqual(compareTour(4, folder), {
    state: "mismatch", native, wasi, sameFailure: [], different: ["one-guide"],
  });
});

test("missing or stale tour reports withhold differences and keep the other failure", () => {
  const folder = mkdtempSync(join(tmp, "private tours "));
  const native = join(folder, "tour-blasto-native.blastospec");
  const wasi = join(folder, "tour-blasto-wasi.blastospec");
  const wrong = JSON.parse(readFileSync(join(root, "spec/website/tour-blasto-native.blastospec"), "utf8"));
  wrong.results[0].actual = 3;
  writeFileSync(native, JSON.stringify(wrong));
  const missing = compareTour(1, folder);
  assert.deepEqual(missing.native.failed, ["one-guide"]);
  assert.deepEqual(missing.wasi.skipped, ["one-guide", "two-guides", "guests-only"]);
  assert.equal(missing.different, undefined);
  assert.equal(missing.sameFailure, undefined);

  const other = { ...wrong, target: "blasto-wasi" };
  const stale = structuredClone(other);
  stale.results.at(-1).inputs.guests = 3;
  const incomplete = structuredClone(other);
  delete incomplete.results.at(-1).inputs.staff;
  const outside = structuredClone(other);
  outside.results.at(-1).actual = 87654;
  for (const bad of [wrong, stale, incomplete, outside, { ...other, revision: 2 }, { ...other, command: "private" },
    { ...other, results: other.results.slice(1) }, "{private"]) {
    writeFileSync(wasi, typeof bad === "string" ? bad : JSON.stringify(bad));
    assert.deepEqual(compareTour(1, folder), missing);
  }
  writeFileSync(wasi, JSON.stringify(other));
  writeFileSync(native, JSON.stringify(other));
  const reversed = compareTour(1, folder);
  assert.deepEqual(reversed.native.skipped, missing.wasi.skipped);
  assert.deepEqual(reversed.wasi.failed, ["one-guide"]);
  assert.equal(reversed.different, undefined);
  assert.equal(reversed.sameFailure, undefined);

  writeFileSync(wasi, JSON.stringify(outside));
  writeFileSync(native, JSON.stringify({ ...outside, target: "blasto-native" }));
  const invalid = compareTour(1, folder);
  assert.deepEqual(invalid.native, reversed.native);
  assert.deepEqual(invalid.wasi, missing.wasi);
  assert.equal(invalid.sameFailure, undefined);
  assert.equal(invalid.different, undefined);
});

test("the selected restaurant target requires all three reports and ignores other files", () => {
  const folder = mkdtempSync(join(tmp, "private restaurant "));
  copyFileSync(join(root, cartPath), join(folder, "cart-results.json"));
  copyFileSync(join(root, greetingPath), join(folder, "greeting-results.json"));
  const pair = replay(2, folder);
  const combined = pair.checks.slice(0, 2);
  const builds = new Map();
  for (const target of ["blasto-native", "blasto-wasi"]) {
    const all = code => replay(code, folder, "--restaurant", target);
    const missing = all(1);
    assert.deepEqual(missing.checks.slice(2).map(item => item.report), ["invalid", "invalid", "invalid"]);
    // Synthetic observations for the three restaurant rules.
    for (const [name, suffix, values] of [
      ["growth-reserve", "-reserve", [0, 0, 0, 1]],
      ["growth-build", "-build", [0, 0, 0, 1]],
      ["steakhouse", "", [0, 1, 1]],
    ]) {
      const file = "spec/website/" + name + ".blastospec";
      const { cases, ...plan } = run(0, checker, "spec", "check", file, "--plan");
      const results = cases.map((row, i) => ({ ...row, actual: values[i] }));
      writeFileSync(join(folder, target + suffix + ".json"), JSON.stringify({ ...plan, target, results }));
    }
    const matched = all(0);
    combined.push(...matched.checks.slice(2));
    assert.equal(matched.state, "examples-match");
    assert.deepEqual(matched.checks.slice(0, 2), pair.checks.slice(0, 2));
    for (const [i, item] of matched.checks.entries()) {
      if (i < 2) continue;
      assert.equal(item.target, target);
      assert.deepEqual(item.passed, pair.checks[i].skipped);
    }
    const build = join(folder, target + "-build.json");
    builds.set(build, readFileSync(build, "utf8"));
    const wrong = JSON.parse(builds.get(build));
    wrong.results.find(row => row.id === "pending").actual = 1;
    writeFileSync(build, JSON.stringify(wrong));
    assert.deepEqual(all(4).checks[3].failed, ["pending"]);
    wrong.target = target === "blasto-native" ? "blasto-wasi" : "blasto-native";
    writeFileSync(build, JSON.stringify(wrong));
    assert.equal(all(1).checks[3].report, "invalid");
    writeFileSync(build, "{private");
    const invalid = all(1);
    assert.equal(invalid.checks[3].report, "invalid");
    assert.deepEqual(invalid.checks[3].skipped, pair.checks[3].skipped);
    assert.deepEqual(invalid.checks[4], matched.checks[4]);
    assert.deepEqual(replay(2, folder), pair);
  }
  for (const [file, original] of builds) writeFileSync(file, original);
  const all = code => replay(code, folder, "--restaurant", "both");
  assert.deepEqual(all(0).checks, combined);

  function change(file, id, actual) {
    const report = JSON.parse(readFileSync(file, "utf8"));
    report.results.find(row => row.id === id).actual = actual;
    writeFileSync(file, JSON.stringify(report));
  }

  // The folder pins each target even when both files contain the same report.
  const native = join(folder, "blasto-native.json");
  const wasi = join(folder, "blasto-wasi.json");
  const build = join(folder, "blasto-wasi-build.json");
  change(build, "pending", 1);
  change(wasi, "two", 0);
  const confirmed = readFileSync(native);
  copyFileSync(wasi, native);
  writeFileSync(wasi, confirmed);
  const swapped = all(1).checks;
  assert.deepEqual(swapped.map(item => item.failed), [[], [], [], [], [], [], ["pending"], []]);
  for (const i of [4, 7]) {
    assert.equal(swapped[i].target, combined[i].target);
    assert.equal(swapped[i].report, "invalid");
    assert.deepEqual(swapped[i].skipped, ["none", "one", "two"]);
  }
  copyFileSync(native, wasi);
  const restored = replay(4, folder, "--restaurant", "blasto-wasi").checks[4];
  assert.deepEqual(restored.failed, ["two"]);
  assert.deepEqual(all(1).checks, swapped.with(7, restored));
  writeFileSync(native, confirmed);
  assert.deepEqual(all(4).checks, swapped.with(7, restored).with(4, combined[4]));

  writeFileSync(build, builds.get(build));
  change(wasi, "two", 1);
  rmSync(join(folder, "blasto-native-reserve.json"));
  const missing = all(1);
  assert.deepEqual(missing.checks[2].skipped, combined[2].passed);
  assert.deepEqual(missing.checks.slice(3), combined.slice(3));

  // Even without either native growth report, both confirmation checks still run.
  rmSync(join(folder, "blasto-native-build.json"));
  for (const file of [native, wasi]) change(file, "two", 0);
  const shared = all(1).checks;
  assert.deepEqual(shared[3].skipped, combined[3].passed);
  assert.deepEqual(shared.map(item => item.failed), [[], [], [], [], ["two"], [], [], ["two"]]);
});

test("directory replay rejects mixed options, invalid locations and missing checkers privately", () => {
  const missing = join(tmp, "private path");
  for (const args of [[], [" "], ["--cart"], [tmp, "--restaurant"], [tmp, "--restaurant", "private"],
    [tmp, "--tour"], [tmp, "--tour", "private"], [tmp, "--tour", "blasto-browser"],
    [tmp, "--restaurant", "blasto-browser"], [tmp, "--tour", "both", "--tour", "blasto-wasi"],
    [tmp, "--restaurant", "both", "--tour", "both"], [tmp, "--tour", "both", "--restaurant", "both"],
    [tmp, "--tour", "blasto-native", "--restaurant", "blasto-wasi"],
    [tmp, "--cart", missing], [tmp, "--reports", missing]]) {
    const result = spawnSync(process.execPath, ["spec/check-website.mjs", "--reports", ...args],
      { cwd: root, encoding: "utf8", timeout: 5000 });
    assert.equal(result.status, 1);
    assert.equal(result.stdout, "");
    assert.match(result.stderr, /Usage:/);
    assert.doesNotMatch(result.stderr, /private/);
  }
  const link = join(tmp, "private link");
  symlinkSync(join(root, "spec/website"), link, "junction");
  for (const path of [missing, cartPath, link]) {
    const invalid = replay(1, path);
    assert.equal(invalid.state, "invalid");
    assert.equal(invalid.checks, undefined);
  }
  const result = spawnSync(process.execPath, ["spec/check-website.mjs", "--reports", "spec/website"],
    { cwd: root, encoding: "utf8", timeout: 5000, env: { ...process.env, BLASTO_SPEC_TEST_CLI: missing } });
  assert.equal(result.status, 1);
  assert.equal(result.stderr, "");
  assert.doesNotMatch(result.stdout, /private|passed/);
  assert.equal(JSON.parse(result.stdout).state, "invalid");
});

test("disagreement on the exit code or a single ID withholds both summaries", () => {
  const native = { code: 2, reply: replay(2, "spec/website") };
  const other = structuredClone(native);
  other.reply.checks.at(-1).skipped[0] = "private";
  for (const reference of [{ ...native, code: 0 }, other]) {
    const result = agreedSummary(native, reference);
    assert.equal(result.code, 1);
    assert.equal(result.reply.state, "invalid");
    assert.match(result.reply.message, /disagree/);
    assert.doesNotMatch(JSON.stringify(result), /private|passed|skipped/);
  }
});

test("one guide rides out and both ride back, with the same guests and assignments", () => {
  const ids = ["no-guides-riding", "one-guide-riding", "both-guides-riding"];
  const read = target => readFileSync(join(root, "spec/website/tour-riders-" + target + ".blastospec"), "utf8");
  const native = read("blasto-native");
  const wasi = read("blasto-wasi");
  function compare(code, a, b) {
    const result = checkRiders(a, b);
    assert.equal(result.code, code);
    const { checks, state } = result.summary;
    assert.equal(state, { 0: "examples-match", 1: "invalid", 4: "mismatch" }[code]);
    assert.doesNotMatch(JSON.stringify(result), /private|expected|actual|inputs|guests|assigned|\.json/);
    assert.deepEqual(checks.map(row => row.target), ["python", "blasto-native", "blasto-wasi"]);
    assert.deepEqual(checks[0].passed, ids);
    return checks;
  }
  const reversed = JSON.parse(wasi);
  reversed.results.reverse();
  const matches = compare(0, native, JSON.stringify(reversed));
  for (const row of matches) assert.deepEqual(row.passed, ids);

  const copied = JSON.parse(native);
  const [, outward, back] = copied.results;
  back.actual = outward.actual;
  const wrong = compare(4, JSON.stringify(copied), wasi);
  assert.deepEqual(wrong[1].failed, [back.id]);
  assert.deepEqual(wrong[2], matches[2]);

  const swapped = JSON.parse(wasi);
  const [, first, last] = swapped.results;
  [first.actual, last.actual] = [last.actual, first.actual];
  const both = compare(4, JSON.stringify(copied), JSON.stringify(swapped));
  assert.deepEqual(both[1], wrong[1]);
  assert.deepEqual(both[2].failed, [back.id, outward.id]);

  // Invalidating the last row must hide earlier passes but preserve the other target's failure.
  last.inputs.riding = first.inputs.riding;
  const stale = compare(1, JSON.stringify(copied), JSON.stringify(swapped));
  assert.deepEqual(stale[1], wrong[1]);
  assert.deepEqual(stale[2].skipped, ids);
  assert.deepEqual(stale[2].passed, []);
  assert.deepEqual(stale[2].failed, []);
  // A missing return count invalidates the report even if the seat count is correct.
  const unknown = JSON.parse(wasi);
  delete unknown.results.at(-1).inputs.riding;
  assert.deepEqual(compare(1, JSON.stringify(copied), JSON.stringify(unknown)), stale);
  // The same valid JSON, padded to the file limit and one byte beyond it.
  const atLimit = wasi + " ".repeat(65536 - Buffer.byteLength(wasi));
  assert.deepEqual(compare(4, JSON.stringify(copied), atLimit), wrong);
  assert.deepEqual(compare(1, JSON.stringify(copied), atLimit + " "), stale);
  const mixed = compare(1, wasi, native);
  assert.deepEqual(mixed.slice(1).map(row => row.skipped), [ids, ids]);
  const malformed = compare(1, "{private", wasi.replace(/"actual"\s*:/, '"actual": 0, "actual":'));
  assert.deepEqual(malformed, mixed);
});

function cartFolder(report) {
  const folder = mkdtempSync(join(tmp, "private cart "));
  if (report) writeFileSync(join(folder, "cart-results.json"), JSON.stringify(report));
  return folder;
}

function compareCart(code, offline, browser) {
  const result = run(code, process.execPath, "spec/check-website.mjs", "--compare-cart", offline, browser);
  assert.equal(result.state, { 0: "examples-match", 1: "invalid", 4: "mismatch" }[code]);
  assert.doesNotMatch(JSON.stringify(result), /private|54321|87654|\.json|inputs|actual|expected/);
  return result;
}

test("cart comparison separates different totals from shared wrong answers", () => {
  const offline = cartFolder(cart);
  const reversed = structuredClone(cart);
  reversed.results.reverse();
  const matched = compareCart(0, offline, cartFolder(reversed));
  assert.deepEqual(matched.offline.passed, cartIds);
  assert.deepEqual(matched.browser, matched.offline);
  assert.deepEqual(matched.different, []);

  reversed.results[1].actual = 87654;
  const wrong = cartFolder(reversed);
  const mismatch = compareCart(4, offline, wrong);
  assert.deepEqual(mismatch.offline, matched.offline);
  assert.deepEqual(mismatch.browser.failed, ["free"]);
  assert.deepEqual(mismatch.browser.passed, ["three", "empty", "four"]);
  assert.deepEqual(mismatch.different, ["free"]);
  assert.deepEqual(compareCart(4, wrong, offline).offline, mismatch.browser);

  const shared = compareCart(4, wrong, cartFolder(reversed));
  assert.deepEqual(shared.offline, mismatch.browser);
  assert.deepEqual(shared.browser, mismatch.browser);
  assert.deepEqual(shared.different, []);
  reversed.results[1].actual = 54321;
  assert.deepEqual(compareCart(4, wrong, cartFolder(reversed)).different, ["free"]);
});

test("a second cart changes only the cart check when replaying the greeting and both tours", () => {
  const a = structuredClone(cart);
  const b = structuredClone(cart);
  a.results.find(row => row.id === "free").actual = 1;
  b.results.find(row => row.id === "empty").actual = 1;
  const offline = cartFolder(a);
  const browser = cartFolder(b);
  for (const folder of [offline, browser]) {
    for (const file of ["greeting-results.json", "tour-blasto-native.blastospec", "tour-blasto-wasi.blastospec"]) {
      copyFileSync(join(root, "spec/website", file), join(folder, file));
    }
  }
  const [first, ...others] = replay(4, offline, "--tour", "both").checks;
  const [second, ...repeated] = replay(4, browser, "--tour", "both").checks;
  assert.deepEqual(repeated, others);
  assert.deepEqual(first.failed, ["free"]);
  assert.deepEqual(second.failed, ["empty"]);
  assert.deepEqual(compareCart(4, offline, browser), {
    state: "mismatch", offline: first, browser: second, different: ["empty", "free"],
  });

  b.results.at(-1).inputs.price = 54321;
  writeFileSync(join(browser, "cart-results.json"), JSON.stringify(b));
  const [invalid, ...rest] = replay(1, browser, "--tour", "both").checks;
  assert.deepEqual(rest, others);
  assert.deepEqual(invalid.skipped, cartIds);
  assert.deepEqual(compareCart(1, offline, browser), { state: "invalid", offline: first, browser: invalid });
});

test("invalid carts skip all four cases and withhold differences even on a late error", () => {
  const wrong = structuredClone(cart);
  wrong.results[0].actual = 87654;
  const offline = cartFolder(wrong);
  const browser = cartFolder();
  const stale = structuredClone(wrong);
  stale.results.at(-1).inputs.price = 54321;
  for (const report of [
    stale, greeting, { ...cart, revision: 2 }, { ...cart, target: "blasto-worker" },
    { ...cart, output: { ...cart.output, unit: "private" } }, { ...cart, results: cart.results.slice(1) },
    { ...cart, results: [...cart.results.slice(1), cart.results[1]] }, { ...cart, command: "private" },
    "{private", JSON.stringify(cart).replace('"version":2', '"version":2,"version":2'),
    JSON.stringify(cart).padEnd(65537), Buffer.from([0xff]),
  ]) {
    writeFileSync(join(browser, "cart-results.json"),
      typeof report === "string" || Buffer.isBuffer(report) ? report : JSON.stringify(report));
    const result = compareCart(1, offline, browser);
    assert.equal(result.different, undefined);
    assert.deepEqual(result.offline.failed, ["three"]);
    assert.equal(result.browser.report, "invalid");
    assert.deepEqual(result.browser.passed, []);
    assert.deepEqual(result.browser.failed, []);
    assert.deepEqual(result.browser.skipped, cartIds);
  }
  const invalid = compareCart(1, browser, offline);
  assert.deepEqual(invalid.offline.skipped, cartIds);
  assert.deepEqual(invalid.browser.failed, ["three"]);
});

test("comparison rejects linked folders and needs distinct regular files", () => {
  const offline = cartFolder(cart);
  const link = join(tmp, "private alias");
  symlinkSync(offline, link, "junction");
  assert.equal(compareTour(1, link).native, undefined);
  const missing = compareCart(1, offline, cartFolder());
  assert.deepEqual(missing.offline.passed, cartIds);
  assert.deepEqual(missing.browser.skipped, cartIds);
  assert.equal(missing.different, undefined);
  for (const folder of [offline, cartPath, join(tmp, "private missing"), link]) {
    assert.equal(compareCart(1, offline, folder).offline, undefined);
  }
  const file = join(offline, "cart-results.json");
  const unsafe = [path => mkdirSync(path), path => linkSync(file, path)];
  if (process.platform !== "win32") {
    unsafe.push(path => symlinkSync(file, path), path => assert.equal(spawnSync("mkfifo", [path]).status, 0));
  }
  for (const create of unsafe) {
    const folder = cartFolder();
    create(join(folder, "cart-results.json"));
    const invalid = compareCart(1, folder, "spec/website");
    assert.equal(invalid.offline, undefined);
    assert.equal(invalid.browser, undefined);
  }
});

test("cart and tour comparison reject mixed options and need both checkers", () => {
  const folder = cartFolder(cart);
  const compare = (flag, args) => spawnSync(process.execPath, ["spec/check-website.mjs", flag, ...args],
    { cwd: root, encoding: "utf8", timeout: 5000,
      env: { ...process.env, BLASTO_SPEC_TEST_CLI: join(tmp, "private missing") } });
  for (const [flag, valid, invalid] of [
    ["--compare-cart", [folder, "spec/website"], [[], [folder], [folder, " "], ["--reports", folder],
      [folder, "--cart"], [folder, "spec/website", "--restaurant", "blasto-native"]]],
    ["--compare-tour", ["spec/website"], [[], [" "], ["--reports"], [folder, folder], [folder, "--tour", "both"]]],
  ]) {
    for (const args of invalid) {
      const result = compare(flag, args);
      assert.equal(result.status, 1);
      assert.equal(result.stdout, "");
      assert.match(result.stderr, /Usage:/);
      assert.ok(result.stderr.includes(flag));
      assert.doesNotMatch(result.stderr, /private/);
    }
    const missing = compare(flag, valid);
    assert.equal(missing.status, 1);
    assert.equal(missing.stderr, "");
    assert.doesNotMatch(missing.stdout, /private|passed|sameFailure|different/);
    assert.equal(JSON.parse(missing.stdout).state, "invalid");
  }
});
