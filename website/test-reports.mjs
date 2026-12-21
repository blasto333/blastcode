// The docs suite checks the save path even without a local WebAssembly build.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { replay, saveCart } from "./spec/replay.mjs";

const sample = name => readFileSync(new URL("../spec/website/" + name + "-results.json", import.meta.url), "utf8");
const cart = sample("cart");
const greeting = sample("greeting");
const dir = mkdtempSync(join(tmpdir(), "blasto-replay-"));
try {
  const output = join(dir, "reports");
  const wrong = JSON.parse(cart);
  wrong.results[0].actual++;
  assert.throws(() => replay(JSON.stringify(wrong), greeting, output), { status: 4 });
  assert.throws(() => replay(greeting, cart, output), { status: 1 });
  assert.equal(existsSync(output), false);
  const link = join(dir, "public");
  symlinkSync(fileURLToPath(new URL("./public", import.meta.url)), link, "junction");
  assert.throws(() => replay(cart, greeting, join(link, "results")), /outside the checkout/);
  const browser = join(dir, "browser");
  assert.throws(() => saveCart(cart, join(link, "browser")), /outside the checkout/);
  saveCart(cart, browser);
  assert.throws(() => saveCart(greeting, browser), { code: "EEXIST" });
  assert.deepEqual(readdirSync(browser), ["cart-results.json"]);
  assert.equal(readFileSync(join(browser, "cart-results.json"), "utf8"), cart);
  assert.deepEqual(replay(cart, greeting), replay(cart, greeting, output));
  assert.throws(() => replay(cart, greeting, output), { code: "EEXIST" });
  assert.deepEqual(readdirSync(output).sort(), ["cart-results.json", "greeting-results.json"]);
  assert.equal(readFileSync(join(output, "cart-results.json"), "utf8"), cart);
  assert.equal(readFileSync(join(output, "greeting-results.json"), "utf8"), greeting);

  // The full site build has both local programs. Running docs alone needs neither.
  if (existsSync(new URL("./generated/greeting/program.wasm", import.meta.url)) &&
      existsSync(new URL("./public/demos/cart.wasm", import.meta.url))) {
    const fresh = join(dir, "fresh");
    const command = fileURLToPath(new URL("./test-feature.mjs", import.meta.url));
    execFileSync(process.execPath, [command, "--save", fresh]);
    for (const [name, expected] of [["cart", cart], ["greeting", greeting]]) {
      const data = readFileSync(join(fresh, name + "-results.json"), "utf8");
      assert.deepEqual(JSON.parse(data), JSON.parse(expected));
    }
    const tour = join(dir, "tour");
    for (const flags of [["--tour", "--restaurant"], ["--restaurant", "--tour"], ["--tour", "--tour"]]) {
      assert.throws(() => execFileSync(process.execPath, [command, ...flags, "--save", tour],
        { stdio: "pipe" }), { status: 1 });
      assert.equal(existsSync(tour), false);
    }
    const run = execFileSync(process.execPath, [command, "--tour", "--save", tour], { encoding: "utf8" });
    const groups = JSON.parse(run.trimEnd().split("\n").at(-1));
    assert.deepEqual(readdirSync(tour).sort(), [
      "cart-results.json", "greeting-results.json", "tour-blasto-native.json", "tour-blasto-wasi.json",
    ]);
    const tourReports = {};
    for (const [i, target] of ["blasto-native", "blasto-wasi"].entries()) {
      assert.deepEqual(groups[i].checks.map(c => c.target), ["blasto-browser", "blasto-worker", target]);
      assert.deepEqual(groups[i].checks.map(c => c.passed.length), [4, 4, 3]);
      tourReports[target] = readFileSync(join(tour, "tour-" + target + ".json"), "utf8");
      assert.deepEqual(JSON.parse(tourReports[target]).results.map(r => r.actual), [4, 6, 2]);
    }
    assert.deepEqual(replay(cart, greeting, undefined, { tourReports }), groups);
    const missed = join(dir, "missed");
    const wrongSeats = JSON.parse(tourReports["blasto-wasi"]);
    wrongSeats.results[0].actual = 3;
    const badTrip = data => replay(cart, greeting, missed, {
      tourReports: { ...tourReports, "blasto-wasi": data },
    });
    assert.throws(() => badTrip(JSON.stringify(wrongSeats)), { status: 4 });
    assert.throws(() => badTrip(tourReports["blasto-native"]), { status: 1 });
    assert.equal(existsSync(missed), false);

    const all = join(dir, "all");
    const stdout = execFileSync(process.execPath, [command, "--restaurant", "--save", all], { encoding: "utf8" });
    const summaries = JSON.parse(stdout.trimEnd().split("\n").at(-1));
    assert.equal(readdirSync(all).length, 8);
    assert.equal(summaries.length, 2);
    const growthReports = {}, tableReports = {};
    for (const [i, target] of ["blasto-native", "blasto-wasi"].entries()) {
      const checks = summaries[i].checks;
      assert.deepEqual(checks.map(c => c.target), ["blasto-browser", "blasto-worker", target, target, target]);
      assert.deepEqual(checks.map(c => c.passed.length), [4, 4, 4, 4, 3]);
      const read = suffix => readFileSync(join(all, target + suffix + ".json"), "utf8");
      growthReports[target] = { reserve: read("-reserve"), build: read("-build") };
      tableReports[target] = read("");
    }
    const restaurant = { growthReports, tableReports };
    assert.throws(() => replay(cart, greeting, missed, { ...restaurant, tourReports }), /Choose the tour/);
    assert.equal(existsSync(missed), false);
    const savedCart = readFileSync(join(all, "cart-results.json"), "utf8");
    const savedGreeting = readFileSync(join(all, "greeting-results.json"), "utf8");
    assert.deepEqual(JSON.parse(savedCart), JSON.parse(cart));
    assert.deepEqual(JSON.parse(savedGreeting), JSON.parse(greeting));
    assert.deepEqual(replay(savedCart, savedGreeting, undefined, restaurant), summaries);
    const rejected = join(dir, "rejected");
    const changed = JSON.parse(tableReports["blasto-wasi"]);
    changed.results[2].actual = 0;
    tableReports["blasto-wasi"] = JSON.stringify(changed);
    assert.throws(() => replay(cart, greeting, rejected, restaurant), { status: 4 });
    assert.equal(existsSync(rejected), false);
    tableReports["blasto-wasi"] = tableReports["blasto-native"];
    assert.throws(() => replay(cart, greeting, rejected, restaurant), { status: 1 });
    assert.equal(existsSync(rejected), false);
  }
} finally {
  rmSync(dir, { recursive: true, force: true });
}
