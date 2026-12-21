// Combined checkout only. These reports are synthetic, not evidence of a run.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const cli = fileURLToPath(new URL("explain.mjs", import.meta.url));
const sample = name => JSON.parse(readFileSync(new URL("../spec/" + name + ".json", import.meta.url)));
const secret = "PRIVATE_OWNER_NOTE";
const cwd = mkdtempSync(join(tmpdir(), "blasto-explain-"));

function explain(status, spec, target, ...reports) {
  const files = [spec, ...reports].map((data, i) => {
    const path = join(cwd, i + ".json");
    writeFileSync(path, JSON.stringify(data));
    return path;
  });
  if (target) files.splice(1, 0, "--target", target);
  return invoke(status, ...files);
}

function invoke(status, ...files) {
  const run = spawnSync(process.execPath, [cli, ...files], { cwd, encoding: "utf8", timeout: 15000, env: {} });
  if (run.error) throw run.error;
  assert.ok(!(run.stdout + run.stderr).includes(secret));
  assert.equal(run.status, status, run.stderr);
  if (status === 1) {
    assert.equal(run.stdout, "");
    assert.ok(run.stderr.trim());
    if (files[0] === "--compare-cart" && files.length === 3) {
      assert.equal(run.stderr, "Cannot compare carts. Check both reports and the local Blasto release build.\n");
    }
  } else {
    assert.equal(run.stderr, "");
    assert.ok(run.stdout.trim());
  }
  return run.stdout;
}

// Use two separate copies, even when the reported totals agree.
function checkCarts() {
  const cart = sample("website/cart-results");
  function save(report) {
    const dir = mkdtempSync(join(cwd, secret + " "));
    if (report !== undefined) {
      const text = typeof report === "string" ? report : JSON.stringify(report);
      writeFileSync(join(dir, "cart-results.json"), text);
    }
    return dir;
  }
  function changed(charges) {
    const copy = structuredClone(cart);
    for (const row of copy.results) row.actual = charges[row.id] ?? row.actual;
    return copy;
  }
  const compare = (status, ...args) => invoke(status, "--compare-cart", ...args);
  const correct = save(cart);
  const bad = changed({ free: 4294967295 });
  const first = save(bad);
  bad.results.reverse();
  const text = JSON.stringify(bad);
  const atLimit = text + " ".repeat(65536 - Buffer.byteLength(text));
  assert.equal(compare(0, correct, save(cart)), "Both reports match all four cart examples.\n");
  assert.equal(compare(4, first, save(atLimit)),
    "Free items (free) · Both reports show the same wrong total.\n");

  const left = "The first report fails. The second matches.\n";
  const right = "The first report matches. The second fails.\n";
  assert.equal(compare(4, first, correct), "Free items (free) · " + left);
  assert.equal(compare(4, correct, first), "Free items (free) · " + right);
  const a = save(changed({ three: 87654, free: 98765, four: 54321 }));
  const b = save(changed({ empty: 99999, free: 87654 }));
  const conflict = "Free items (free) · Both reports show different wrong totals.\n";
  for (const [one, two, x, y] of [[a, b, left, right], [b, a, right, left]]) {
    assert.equal(compare(4, one, two), "Three items (three) · " + x + "Empty cart (empty) · " + y +
      conflict + "Four items (four) · " + x);
  }

  // A late error must suppress even a real failure in the other report.
  const stale = structuredClone(cart);
  stale.results.at(-1).inputs.price = 54321;
  for (const invalid of [
    undefined, stale, { ...cart, target: "blasto-worker" }, { ...cart, revision: 2 },
    { ...cart, command: secret }, { ...cart, results: cart.results.slice(1) },
    changed({ free: 4294967296 }), atLimit + " ", "{" + secret,
    text.replace('"version":2', '"version":2,"version":2'),
  ]) {
    const missing = save(invalid);
    compare(1, first, missing);
    compare(1, missing, first);
  }
  compare(1, first, first);
  compare(1, first);
  compare(1, first, correct, secret);
}

function measured({ operation, revision, inputs, output, examples }, target, values) {
  return { version: 2, operation, revision, inputs, output, target,
    results: examples.map(({ id, inputs }) => ({ id, inputs, actual: values[id] })) };
}

try {
  const room = sample("room");
  room.examples.find(row => row.id === "two").rule = secret;
  const correct = sample("room-results-v2");
  const { start, two } = Object.fromEntries(correct.results.map(row => [row.id, row]));
  const wrong = { ...correct, results: [{ ...two, actual: 1 }, start] };
  const fixed = explain(0, room, "python", wrong, correct);
  assert.match(fixed, /python.*revision 1/);
  assert.match(fixed, /0 arrivals.*5 seats left.*Both match/);
  assert.match(fixed, /2 arrivals.*3 seats left.*1 seat left.*3 seats left.*Now matches/);
  assert.match(explain(4, room, "python", correct, wrong), /2 arrivals.*1 seat left.*New mismatch/);
  assert.match(explain(4, room, "python", wrong, wrong), /2 arrivals.*Still differs/);
  assert.match(explain(4, room, "python", wrong), /2 arrivals.*3 seats left.*1 seat left.*Mismatch/);

  // Same ID and answer, different input. Withhold even a valid first report.
  const stale = { ...correct, results: [start, { ...two, inputs: { guests: 1 } }] };
  explain(1, room, "python", correct, stale);
  explain(1, room, "python", { ...correct, revision: 2 });
  explain(1, room, "python", sample("room-results"));
  explain(1, room, null, correct);
  explain(1, room, "blasto-native", correct);
  explain(1, room, "unknown", { ...correct, target: "unknown" });
  explain(1, room, "python", { ...correct, results: [start, { ...two, actual: secret }] });
  explain(1, room, "python", { ...correct, results: [start, start] });

  const shop = sample("shop");
  const sale = measured(shop, "blasto-worker", { discount: 400, empty: 0 });
  assert.match(explain(0, shop, sale.target, sale), /500 cents.*20% off.*400 cents.*400 cents.*Match/);
  const cart = sample("cart");
  explain(1, cart, "python", measured(cart, "python", { three: 15, empty: 0, free: 0 }));

  const catalog = sample("catalog");
  const prices = sample("catalog-results");
  const matches = explain(0, catalog, "python", prices);
  assert.match(matches, /item 2.*0 cents.*0 cents.*Match/);
  assert.match(matches, /item 3.*no known price.*no known price.*Match/);
  explain(1, catalog, "python", { ...prices, version: 2 });
  explain(1, catalog, "blasto-native", prices);
  const free = prices.results.find(row => row.inputs.item === 2);
  const absent = prices.results.find(row => row.inputs.item === 3);
  [free.actual, absent.actual] = [absent.actual, free.actual];
  const swapped = explain(4, catalog, "python", prices);
  assert.match(swapped, /item 2.*0 cents.*no known price.*Mismatch/);
  assert.match(swapped, /item 3.*no known price.*0 cents.*Mismatch/);
  absent.actual = null;
  explain(1, catalog, "python", prices);
  checkCarts();
  console.log("Checked explanations by input, report order, target, privacy, missing prices and cart failures.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
