import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import cart from "./website/cart-results.json" with { type: "json" };
import greeting from "./website/greeting-results.json" with { type: "json" };
import cartSpec from "../website/spec/cart.json" with { type: "json" };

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
      const file = ["website/spec/" + name + ".json"];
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
    const single = run(0, checker, "spec", "check", "website/spec/" + name + ".json");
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
    const single = run(0, checker, "spec", "check", "website/spec/" + name + ".json",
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
    const single = run(4, checker, "spec", "check", "website/spec/" + name + ".json",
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
  mkdirSync(join(tmp, "website/spec"), { recursive: true });
  copyFileSync(join(root, "spec/check-website.mjs"), script);
  copyFileSync(join(root, "website/spec/greeting.json"), join(tmp, "website/spec/greeting.json"));
  writeFileSync(join(tmp, "website/spec/cart.json"), "{");
  const result = run(1, process.execPath, script, ...both);
  assert.equal(result.cart.file, "invalid");
  assert.equal(result.cart.report, "skipped");
  assert.deepEqual(result.greeting.passed, greetingIds);
  const pair = run(1, checker, "spec", "check", join(tmp, "website/spec/cart.json"),
    "--results", cartPath, "--target", "blasto-browser", "--also", "website/spec/greeting.json",
    "--results", greetingPath, "--target", "blasto-worker");
  assert.equal(pair.checks[0].file, "invalid");
  assert.equal(pair.checks[0].report, "skipped");
  assert.deepEqual(pair.checks[1].passed, result.greeting.passed);

  const bad = structuredClone(cartSpec);
  bad.examples[0].id = "private-id";
  bad.examples[0].expected = "private-answer";
  writeFileSync(join(tmp, "website/spec/cart.json"), JSON.stringify(bad));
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
