// Combined checkout only. These reports are synthetic, not evidence of a run.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { linkSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const cli = fileURLToPath(new URL("explain.mjs", import.meta.url));
const fixture = name => JSON.parse(readFileSync(new URL(name + ".json", import.meta.url)));
const sample = name => JSON.parse(readFileSync(new URL("../spec/" + name + (/-results(-v\d+)?$/.test(name) ? ".json" : ".blastospec"), import.meta.url)));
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

function runCommand(status, ...args) {
  const run = spawnSync(process.execPath, args, { cwd, encoding: "utf8", timeout: 15000, env: {} });
  if (run.error) throw run.error;
  assert.ok(!(run.stdout + run.stderr).includes(secret));
  assert.equal(run.status, status, run.stderr);
  return run;
}

function invoke(status, ...files) {
  const run = runCommand(status, cli, ...files);
  if (status === 1) {
    assert.equal(run.stdout, "");
    assert.ok(run.stderr.trim());
    if (files[0] === "--check-build" && files.length === 4 && ["blasto-native", "blasto-wasi"].includes(files[3])) {
      assert.equal(run.stderr, "Restaurant test build unchecked. Check the report, target and local Blasto release build.\n");
    }
    if (files[0] === "--check-reserve" && files.length === 4 && ["blasto-native", "blasto-wasi"].includes(files[3])) {
      assert.equal(run.stderr, "Reserve examples skipped. Check the report, target and local Blasto release build.\n");
    }
    if (files[0] === "--check-confirmations" && files.length === 4 && ["blasto-native", "blasto-wasi"].includes(files[3])) {
      assert.equal(run.stderr, "Table confirmations skipped. Check the report, target and local Blasto release build.\n");
    }
    if (files[0] === "--compare-cart" && files.length === 3) {
      assert.equal(run.stderr, "Cannot compare carts. Check both reports and the local Blasto release build.\n");
    }
    if (files[0] === "--compare-tour" && files.length === 2) {
      assert.equal(run.stderr, "Cannot compare tour builds. Check both reports and the local Blasto release build.\n");
    }
  } else {
    assert.equal(run.stderr, "");
    assert.ok(run.stdout.trim());
  }
  return run.stdout;
}

function saveReports(files) {
  const dir = mkdtempSync(join(cwd, secret + " "));
  for (const [name, report] of Object.entries(files)) {
    if (report === undefined) continue;
    const text = typeof report === "string" ? report : JSON.stringify(report);
    writeFileSync(join(dir, name), text);
  }
  return dir;
}

function change(report, values) {
  const copy = structuredClone(report);
  for (const row of copy.results) row.actual = values[row.id] ?? row.actual;
  return copy;
}

// Use two separate copies, even when the reported totals agree.
function checkCarts() {
  const cart = sample("website/cart-results");
  const save = report => saveReports({ "cart-results.json": report });
  const changed = values => change(cart, values);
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

function checkWebsiteFolders() {
  const cart = sample("website/cart-results");
  const greeting = sample("website/greeting-results");
  const save = (totals, responses) => saveReports({
    "cart-results.json": totals, "greeting-results.json": responses,
  });
  const check = (status, first, second, firstLines, secondLines) => {
    const run = runCommand(status, cli, "--check-website", first, second);
    assert.equal(run.stderr, "");
    assert.equal(run.stdout, [
      ...firstLines.map(line => "First · " + line),
      ...secondLines.map(line => "Second · " + line),
    ].join("\n") + "\n");
  };
  const totals = "Browser cart · All four totals match.";
  const responses = "Worker greeting · All four responses match.";
  const free = "Browser cart · Failed (free) · The cart charged for free items.";
  const visit = "Worker greeting · Failed (visit) · A normal visit should return HTTP 200.";
  const override = "Worker greeting · Failed (override) · A request to set the hour should return HTTP 400.";
  const skipCart = "Browser cart · Skipped (three, empty, free, four) · Check the report and cart inputs.";
  const skipGreeting = "Worker greeting · Skipped (visit, override, post, head) · Check the report and request numbers.";

  const charged = change(cart, { free: 1 });
  const wrongHour = change(greeting, { override: 200 });
  const swapped = structuredClone(wrongHour);
  const post = swapped.results.find(row => row.id === "post");
  const head = swapped.results.find(row => row.id === "head");
  [post.inputs, head.inputs] = [head.inputs, post.inputs]; // Both answers still say 405.
  const down = change(greeting, { visit: 503 });
  down.results.reverse();
  const first = save(charged, swapped);
  const second = save(cart, down);
  const fixedInputs = save(charged, wrongHour);
  const good = save(cart, greeting);
  check(1, first, second, [free, skipGreeting], [totals, visit]);
  check(1, second, first, [totals, visit], [free, skipGreeting]);
  check(4, fixedInputs, second, [free, override], [totals, visit]);
  check(4, fixedInputs, good, [free, override], [totals, responses]);
  check(4, good, second, [totals, responses], [totals, visit]);
  check(0, good, save(cart, greeting), [totals, responses], [totals, responses]);

  // The greeting rows are reversed. Show both failures in rule order under the same folder.
  const multiple = save(charged, change(down, { override: 200 }));
  check(4, multiple, good, [free, visit, override], [totals, responses]);
  check(4, good, multiple, [totals, responses], [free, visit, override]);

  const compare = (status, first, second, ...lines) => {
    const run = runCommand(status, cli, "--compare-website", first, second);
    assert.equal(run.stderr, "");
    assert.equal(run.stdout, lines.join("\n") + "\n");
  };
  const correctedFree = "Browser cart · Corrected (free) · Only the first report failed. The cart charged for free items.";
  const correctedHour = "Worker greeting · Corrected (override) · Only the first report failed. A request to set the hour should return HTTP 400.";
  const newVisit = "Worker greeting · New failure (visit) · A normal visit should return HTTP 200.";
  const firstInvalid = "Worker greeting · First report invalid · Skipped (visit, override, post, head) · Check the report and request numbers.";
  const secondVisit = "Worker greeting · Second report · Failed (visit) · A normal visit should return HTTP 200.";
  compare(1, first, second, correctedFree, firstInvalid, secondVisit);
  compare(1, second, first,
    "Browser cart · New failure (free) · The cart charged for free items.",
    "Worker greeting · First report · Failed (visit) · A normal visit should return HTTP 200.",
    "Worker greeting · Second report invalid · Skipped (visit, override, post, head) · Check the report and request numbers.");
  compare(4, fixedInputs, second, correctedFree, newVisit, correctedHour);
  compare(0, fixedInputs, good, correctedFree, correctedHour);
  compare(0, good, save(cart, greeting),
    "Browser cart · Both reports match the examples.", "Worker greeting · Both reports match the examples.");

  // Different wrong values still fail the same examples. Never print those values.
  const mixed = save(change(cart, { empty: 87654, free: 98765 }), change(greeting, { visit: 599, post: 503 }));
  compare(4, multiple, mixed,
    "Browser cart · New failure (empty) · The cart charged for an empty order.",
    "Browser cart · Still failing (free) · The cart charged for free items.",
    "Worker greeting · Still failing (visit) · A normal visit should return HTTP 200.",
    correctedHour,
    "Worker greeting · New failure (post) · A POST request should return HTTP 405.");

  // One bad row hides that report's apparent failures, including earlier rows.
  const stale = structuredClone(wrongHour);
  stale.results.at(-1).id = secret;
  for (const bad of [undefined, stale, "{" + secret, { ...down, target: cart.target }, { ...down, revision: 2 }]) {
    const invalid = save(charged, bad);
    check(1, invalid, fixedInputs, [free, skipGreeting], [free, override]);
    compare(1, invalid, second, correctedFree,
      bad === undefined ? firstInvalid.replace("invalid", "missing") : firstInvalid, secondVisit);
  }
  const noCart = save(undefined, down);
  check(1, first, noCart, [free, skipGreeting], [skipCart, visit]);
  const firstFree = "Browser cart · First report · Failed (free) · The cart charged for free items.";
  const missing = "Browser cart · Second report missing · Skipped (three, empty, free, four) · Check the report and cart inputs.";
  compare(1, first, noCart, firstFree, missing, firstInvalid, secondVisit);
  compare(1, fixedInputs, noCart, firstFree, missing, newVisit, correctedHour);
  check(1, save(greeting, cart), good, [skipCart, skipGreeting], [totals, responses]);
  const alias = save(cart);
  linkSync(join(good, "greeting-results.json"), join(alias, "greeting-results.json"));
  for (const flag of ["--check-website", "--compare-website"]) {
    invoke(1, flag, good);
    invoke(1, flag, good, first, secret);
    invoke(1, flag, first, join(cwd, secret));
    invoke(1, flag, first, first + "/.");
    invoke(1, flag, good, alias);
  }
}

function checkTours() {
  const native = sample("website/tour-blasto-native");
  const wasi = sample("website/tour-blasto-wasi");
  wasi.results.reverse();
  const compare = (status, first, second) => invoke(status, "--compare-tour", saveReports({
    "tour-blasto-native.blastospec": first, "tour-blasto-wasi.blastospec": second,
  }));
  assert.equal(compare(0, native, wasi), "Native and WASI match all three tour examples.\n");

  const shared = { "one-guide": 3 };
  const both = "One guide (one-guide) · Native and WASI show the same wrong seat count.\n";
  const first = change(native, shared);
  const second = change(wasi, shared);
  assert.equal(compare(4, first, second), both);
  const extra = { ...shared, "two-guides": 5 };
  assert.equal(compare(4, first, change(wasi, extra)),
    both + "Two guides (two-guides) · Native matches. WASI fails.\n");
  assert.equal(compare(4, change(native, extra), second),
    both + "Two guides (two-guides) · Native fails. WASI matches.\n");
  assert.equal(compare(4, change(native, extra), change(wasi, { "one-guide": 2, "guests-only": 0 })),
    "One guide (one-guide) · Native and WASI show different wrong seat counts.\n" +
    "Two guides (two-guides) · Native fails. WASI matches.\n" +
    "Guests only (guests-only) · Native matches. WASI fails.\n");

  // A confirmed zero is valid. A missing guide count invalidates the whole report.
  for (const report of [first, second]) {
    const missing = structuredClone(report);
    delete missing.results.find(row => row.id === "guests-only").inputs.staff;
    const stale = structuredClone(report);
    stale.results.at(-1).inputs.guests = 1;
    for (const bad of [
      undefined, missing, stale, { ...report, revision: 2 }, { ...report, command: secret },
      { ...report, results: report.results.slice(1) }, change(report, { "one-guide": 7 }),
      "{" + secret, JSON.stringify(report).replace('"version":2', '"version":2,"version":2'),
    ]) {
      if (report === first) compare(1, bad, second);
      else compare(1, first, bad);
    }
  }
  compare(1, second, first);
  compare(1, first, first);
  compare(1, second, second);
  invoke(1, "--compare-tour");
  invoke(1, "--compare-tour", cwd, secret);
}

function invalidRestaurantReports(report, swapped, field) {
  // A stale final example must withhold even an earlier failure in the same report.
  const stale = structuredClone(report);
  stale.results.at(-1).inputs[field] = 0;
  const text = JSON.stringify(report);
  return [
    undefined, swapped, stale, { ...report, revision: 2 }, { ...report, command: secret },
    { ...report, target: report.target === "blasto-native" ? "blasto-wasi" : "blasto-native" },
    { ...report, results: report.results.slice(0, -1) }, change(report, { [report.results.at(-1).id]: 2 }),
    "{" + secret, text.replace('"version":2', '"version":2,"version":2'),
  ];
}

function checkRestaurantPair(complete, {
  flag, suffix, field, failed, matched, skipped, owner, otherSuffix, wasiValues = {}, wasiFailed = failed,
}) {
  const firstFile = "blasto-native" + suffix + ".json";
  const secondFile = "blasto-wasi" + suffix + ".json";
  const native = fixture("restaurant/blasto-native" + suffix);
  const wasi = { ...change(native, wasiValues), target: "blasto-wasi" };
  const other = "blasto-native" + otherSuffix;
  const otherReport = fixture("restaurant/" + other);
  const unrelated = { [other + ".json"]: otherReport };
  function check(status, folder, left, right) {
    const run = runCommand(status, cli, flag, folder, "--target", "both");
    assert.equal(run.stderr, "");
    assert.equal(run.stdout, "Native · " + left + "WASI · " + right + owner);
  }

  // Only this pair counts toward the explanation's exit, even when another rule fails.
  function fullGroup(status, overrides) {
    const folder = saveReports({ ...complete, ...overrides });
    const checker = fileURLToPath(new URL("../spec/check-website.mjs", import.meta.url));
    const group = runCommand(status, checker, "--reports", folder, "--restaurant", "both");
    assert.equal(group.stderr, "");
    assert.equal(JSON.parse(group.stdout).checks.length, 8);
    return folder;
  }
  check(0, fullGroup(0), matched, matched);
  check(4, fullGroup(4, { [firstFile]: native }), failed, matched);
  check(0, fullGroup(4, unrelated), matched, matched);
  check(4, fullGroup(4, { ...unrelated, [firstFile]: native, [secondFile]: wasi }), failed, wasiFailed);
  check(1, fullGroup(1, { ...unrelated, [firstFile]: wasi, [secondFile]: native }), skipped, skipped);
  check(1, fullGroup(1, { ...unrelated, [firstFile]: native, [secondFile]: native }), failed, skipped);
  check(1, fullGroup(1, { ...unrelated, [firstFile]: wasi, [secondFile]: wasi }), skipped, wasiFailed);

  function pair(status, first, second, left, right) {
    const folder = saveReports({
      [firstFile]: first,
      [secondFile]: second,
      ...unrelated,
      ["blasto-wasi" + otherSuffix + ".json"]: "{" + secret,
    });
    check(status, folder, left, right);
  }
  pair(0, complete[firstFile], complete[secondFile], matched, matched);
  pair(4, native, complete[secondFile], failed, matched);
  pair(4, complete[firstFile], wasi, matched, wasiFailed);
  pair(4, native, { ...wasi, results: wasi.results.toReversed() }, failed, wasiFailed);
  pair(1, complete[firstFile], undefined, matched, skipped);
  pair(1, undefined, complete[secondFile], skipped, matched);
  pair(1, undefined, undefined, skipped, skipped);
  for (const report of [native, wasi]) {
    const swapped = { ...otherReport, target: report.target };
    for (const invalid of invalidRestaurantReports(report, swapped, field)) {
      if (report === native) pair(1, invalid, wasi, skipped, wasiFailed);
      else pair(1, native, invalid, failed, skipped);
    }
  }
  invoke(1, flag, join(cwd, secret), "--target", "both");
  invoke(1, flag, cwd, "--target", "both", secret);
}

function checkRestaurant() {
  const complete = {};
  const owner = "Only the owner can approve a real build.\n";
  const verify = "The owner must verify that the link opens the right restaurant on OpenTable.\n";
  const booking = "The restaurant decides who gets the table.\n";
  const missed = "Failed (two) · Neither request for the last table got a confirmation.\n";
  const tableOK = "The report matches all three examples for the last table.\n";
  const buildOK = "The report matches all four restaurant test build examples.\n";
  const reserveOK = "The report matches all four Reserve examples.\n";
  const tableSkip = "Skipped all three confirmation examples. Check the report and target.\n";
  const buildSkip = "Skipped all four test build examples. Check the report and target.\n";
  const reserveSkip = "Skipped all four Reserve examples. Check the report and target.\n";
  const tableMatch = tableOK + booking;
  const buildMatch = buildOK + owner;
  const reserveMatch = reserveOK + verify;
  const pending = "Failed (pending) · The example allowed a test build before the owner approved it.\n";
  const unchecked = "Failed (unchecked) · The example showed Reserve before the owner verified the link.\n";
  const disconnected = "Failed (disconnected) · The example allowed a test build without a connection.\n";
  const hiddenLink = "Failed (ready) · The example hid Reserve despite a verified link.\n";
  function group(status, files, target, expected) {
    const run = runCommand(status, cli, "--check-restaurant", saveReports(files), "--target", target);
    assert.equal(run.stderr, "");
    assert.equal(run.stdout, expected);
  }
  for (const target of ["blasto-native", "blasto-wasi"]) {
    const table = target + ".json";
    const unconfirmed = { ...fixture("restaurant/blasto-native"), target };
    const build = target + "-build.json";
    const reserve = target + "-reserve.json";
    const earlyBuild = { ...fixture("restaurant/blasto-native-build"), target };
    const earlyLink = { ...fixture("restaurant/blasto-native-reserve"), target };
    const correct = {
      "cart-results.json": sample("website/cart-results"),
      "greeting-results.json": sample("website/greeting-results"),
      [table]: change(unconfirmed, { two: 1 }),
      [build]: change(earlyBuild, { pending: 0 }),
      [reserve]: change(earlyLink, { unchecked: 0 }),
    };
    Object.assign(complete, correct);
    const prefix = target === "blasto-native" ? "Native · " : "WASI · ";
    const compare = (status, first, second, expected) => {
      const run = runCommand(status, cli, "--compare-restaurant", first, second, "--target", target);
      assert.equal(run.stderr, "");
      assert.equal(run.stdout, expected);
    };
    const linkPrefix = prefix + "Reserve · ";
    const buildPrefix = prefix + "Test build · ";
    const tablePrefix = prefix + "Confirmations · ";
    const matched = "Both reports match the examples.\n";
    const removed = " (removed) · The example showed Reserve after the link was removed.\n";
    const before = saveReports({ [reserve]: earlyLink, [build]: earlyBuild, [table]: unconfirmed });
    const after = {
      [reserve]: { ...fixture("restaurant-next/blasto-native-reserve"), target },
      [build]: { ...fixture("restaurant-next/blasto-native-build"), target },
    };
    after[reserve].results.reverse();
    const fixed = line => line.replace("Failed", "Corrected").replace(" · ", " · Only the first report failed. ");
    const corrected = linkPrefix + fixed(unchecked) + verify + buildPrefix + fixed(pending) + owner;
    const changes = linkPrefix + "New failure" + removed + corrected;
    const partial = changes + tablePrefix + "First report · " + missed +
      tablePrefix + "Second report missing · " + tableSkip + booking;
    compare(1, before, saveReports(after), partial);
    if (target === "blasto-native") {
      compare(1, fileURLToPath(new URL("restaurant/", import.meta.url)),
        fileURLToPath(new URL("restaurant-next/", import.meta.url)), partial);
    }
    const current = saveReports({ ...after, [table]: unconfirmed });
    compare(4, before, current, changes + tablePrefix + missed.replace("Failed", "Still failing") + booking);
    compare(4, current, before, linkPrefix + fixed("Failed" + removed) +
      linkPrefix + unchecked.replace("Failed", "New failure") + verify +
      buildPrefix + pending.replace("Failed", "New failure") + owner +
      tablePrefix + missed.replace("Failed", "Still failing") + booking);
    compare(0, before, saveReports(correct), corrected + tablePrefix + fixed(missed) + booking);
    const unrelated = { "cart-results.json": change(correct["cart-results.json"], { free: 1 }),
      "greeting-results.json": undefined };
    compare(0, saveReports(correct), saveReports({ ...correct, ...unrelated }), linkPrefix + matched + verify +
      buildPrefix + matched + owner + tablePrefix + matched + booking);

    // A wrong target hides even a valid-looking failure. Later failures stay visible.
    const swapped = { ...earlyLink, target: target === "blasto-native" ? "blasto-wasi" : "blasto-native" };
    compare(1, saveReports(correct), saveReports({ [reserve]: swapped, [build]: earlyBuild, [table]: unconfirmed }),
      linkPrefix + "First report · " + reserveOK + linkPrefix + "Second report invalid · " + reserveSkip + verify +
      buildPrefix + pending.replace("Failed", "New failure") + owner +
      tablePrefix + missed.replace("Failed", "New failure") + booking);

    const invalid = structuredClone(earlyLink);
    invalid.results.at(-1).inputs.verified = 0;
    const hiddenTable = structuredClone(unconfirmed);
    hiddenTable.results.at(-1).id = secret;
    const badFolder = saveReports({ [reserve]: invalid, [build]: unconfirmed, [table]: hiddenTable });
    compare(1, badFolder, before,
      linkPrefix + "First report invalid · " + reserveSkip + linkPrefix + "Second report · " + unchecked + verify +
      buildPrefix + "First report invalid · " + buildSkip + buildPrefix + "Second report · " + pending + owner +
      tablePrefix + "First report invalid · " + tableSkip + tablePrefix + "Second report · " + missed + booking);
    compare(1, saveReports({}), badFolder,
      linkPrefix + "First report missing · " + reserveSkip + linkPrefix + "Second report invalid · " + reserveSkip + verify +
      buildPrefix + "First report missing · " + buildSkip + buildPrefix + "Second report invalid · " + buildSkip + owner +
      tablePrefix + "First report missing · " + tableSkip + tablePrefix + "Second report invalid · " + tableSkip + booking);

    group(0, correct, target, prefix + "Reserve · " + reserveMatch +
      prefix + "Test build · " + buildMatch + prefix + "Confirmations · " + tableMatch);
    group(4, { [reserve]: earlyLink, [build]: earlyBuild, [table]: unconfirmed }, target,
      prefix + "Reserve · " + unchecked + verify + prefix + "Test build · " + pending + owner +
      prefix + "Confirmations · " + missed + booking);
    group(1, { [table]: unconfirmed, [build]: "{" + secret }, target,
      prefix + "Reserve · " + reserveSkip + verify + prefix + "Test build · " + buildSkip + owner +
      prefix + "Confirmations · " + missed + booking);
    const checkTable = (status, files) => invoke(status, "--check-confirmations", saveReports(files), "--target", target);
    const checkBuild = (status, files) => invoke(status, "--check-build", saveReports(files), "--target", target);
    const checkReserve = (status, files) => invoke(status, "--check-reserve", saveReports(files), "--target", target);
    assert.equal(checkBuild(0, correct), buildMatch);
    assert.equal(checkReserve(0, correct), reserveMatch);

    assert.equal(checkTable(0, correct), tableMatch);
    assert.equal(checkTable(4, { [table]: unconfirmed }), missed + booking);
    assert.equal(checkTable(0, { [table]: correct[table] }), tableMatch);

    // Explain just one rule even when other reports fail or go missing.
    const both = { ...correct, [build]: earlyBuild, [reserve]: earlyLink };
    assert.equal(checkTable(0, both), tableMatch);
    assert.equal(checkTable(4, { ...both, [table]: unconfirmed }), missed + booking);
    assert.equal(checkBuild(4, both), pending + owner);
    assert.equal(checkReserve(4, both), unchecked + verify);
    assert.equal(checkBuild(4, { [build]: earlyBuild }), pending + owner);
    assert.equal(checkReserve(4, { [reserve]: earlyLink }), unchecked + verify);
    assert.equal(checkBuild(0, { [build]: correct[build] }), buildMatch);
    assert.equal(checkReserve(0, { [reserve]: correct[reserve] }), reserveMatch);
    assert.equal(checkBuild(4, { ...both, [reserve]: earlyBuild }), pending + owner);
    assert.equal(checkReserve(4, { ...both, [build]: earlyLink }), unchecked + verify);
    const cartFails = change(correct["cart-results.json"], { free: 1 });
    assert.equal(checkBuild(0, { ...correct, "cart-results.json": cartFails }), buildMatch);
    assert.equal(checkReserve(0, { ...correct, [build]: earlyBuild }), reserveMatch);

    const blocked = change(earlyBuild, { suggested: 1, disconnected: 1, approved: 0 });
    blocked.results.reverse();
    assert.equal(checkBuild(4, { ...correct, [build]: blocked }),
      "Failed (suggested) · The example allowed a test build on a suggestion alone.\n" +
      "Failed (disconnected) · The example allowed a test build without a connection.\n" +
      pending + "Failed (approved) · The example blocked an approved test build with a connected account.\n" + owner);
    const hidden = change(earlyLink, { missing: 1, removed: 1, ready: 0 });
    hidden.results.reverse();
    assert.equal(checkReserve(4, { ...correct, [reserve]: hidden }),
      "Failed (missing) · The example showed Reserve without a link.\n" +
      "Failed (removed) · The example showed Reserve after the link was removed.\n" +
      unchecked + "Failed (ready) · The example hid Reserve despite a verified link.\n" + verify);

    const wrong = change(unconfirmed, { none: 1, one: 0 });
    wrong.results.reverse();
    assert.equal(checkTable(4, { [table]: wrong }),
      "Failed (none) · The example confirmed a table without a request.\n" +
      "Failed (one) · The only request for the last table got no confirmation.\n" + missed + booking);

    // A second confirmation is outside the rule's range. Withhold even an earlier failure.
    const invalidTable = { ...both, [table]: change(unconfirmed, { one: 0, two: 2 }) };
    checkTable(1, invalidTable);
    assert.equal(checkBuild(4, invalidTable), pending + owner);
    assert.equal(checkReserve(4, invalidTable), unchecked + verify);
    for (const invalid of invalidRestaurantReports(unconfirmed, earlyLink, "requests")) {
      checkTable(1, { ...both, [table]: invalid });
    }
    for (const invalid of invalidRestaurantReports(earlyBuild, earlyLink, "approved")) {
      checkBuild(1, { ...both, [build]: invalid });
    }
    for (const invalid of invalidRestaurantReports(earlyLink, earlyBuild, "verified")) {
      checkReserve(1, { ...both, [reserve]: invalid });
    }
  }
  for (const flag of ["--check-build", "--check-reserve", "--check-confirmations", "--check-restaurant"]) {
    invoke(1, flag);
    invoke(1, flag, cwd, "--target", secret);
    invoke(1, flag, cwd, "--target", "blasto-native", secret);
  }
  invoke(1, "--check-restaurant", join(cwd, secret), "--target", "both");
  const compare = (...args) => invoke(1, "--compare-restaurant", ...args);
  compare(cwd, cwd + "/.", "--target", "blasto-native");
  compare(cwd, join(cwd, secret), "--target", "blasto-native");
  const left = saveReports(complete);
  const right = saveReports({});
  compare(left, right, "--target", "both");
  compare(left, right, "--target", secret);
  compare(left, right, "--target", "blasto-wasi", secret);
  compare(cwd, "--target", "blasto-native");
  linkSync(join(left, "blasto-native.json"), join(right, "blasto-native.json"));
  compare(left, right, "--target", "blasto-native");

  const links = "Native · Reserve · " + reserveOK + "WASI · Reserve · " + reserveOK + verify;
  const builds = "Native · Test build · " + buildOK + "WASI · Test build · " + buildOK + owner;
  const tables = "Native · Confirmations · " + tableOK + "WASI · Confirmations · " + tableOK + booking;
  group(0, complete, "both", links + builds + tables);
  group(0, { ...complete, "cart-results.json": change(complete["cart-results.json"], { free: 1 }) },
    "both", links + builds + tables);
  const restaurant = { ...complete, "cart-results.json": undefined, "greeting-results.json": undefined };
  group(0, restaurant, "both", links + builds + tables);
  const failures = {
    ...restaurant,
    "blasto-native-reserve.json": change(complete["blasto-native-reserve.json"], { ready: 0 }),
    "blasto-wasi-reserve.json": change(complete["blasto-wasi-reserve.json"], { unchecked: 1 }),
    "blasto-native-build.json": change(complete["blasto-native-build.json"], { disconnected: 1, pending: 1 }),
    "blasto-wasi.json": change(complete["blasto-wasi.json"], { two: 0 }),
  };
  failures["blasto-native-build.json"].results.reverse();
  const failedLinks = "Native · Reserve · " + hiddenLink + "WASI · Reserve · " + unchecked + verify;
  const failedBuilds = "Native · Test build · " + disconnected + "Native · Test build · " + pending +
    "WASI · Test build · " + buildOK + owner;
  const failedTables = "Native · Confirmations · " + tableOK + "WASI · Confirmations · " + missed + booking;
  group(4, failures, "both", failedLinks + failedBuilds + failedTables);

  // A stale Reserve input, a missing build and a private ID withhold just those reports.
  const stale = structuredClone(failures["blasto-native-reserve.json"]);
  stale.results.at(-1).inputs.verified = 0;
  const privateTable = structuredClone(complete["blasto-native.json"]);
  privateTable.results.at(-1).id = secret;
  group(1, { ...failures, "blasto-native-reserve.json": stale, "blasto-wasi-build.json": undefined,
    "blasto-native.json": privateTable }, "both",
    "Native · Reserve · " + reserveSkip + "WASI · Reserve · " + unchecked + verify +
    "Native · Test build · " + disconnected + "Native · Test build · " + pending + "WASI · Test build · " + buildSkip + owner +
    "Native · Confirmations · " + tableSkip + "WASI · Confirmations · " + missed + booking);
  group(1, { ...failures, "blasto-wasi.json": failures["blasto-native.json"],
    "blasto-native.json": failures["blasto-wasi.json"] }, "both", failedLinks + failedBuilds +
    "Native · Confirmations · " + tableSkip + "WASI · Confirmations · " + tableSkip + booking);

  checkRestaurantPair(complete, {
    flag: "--check-reserve", suffix: "-reserve", otherSuffix: "-build", field: "verified", failed: unchecked, owner: verify,
    wasiValues: { unchecked: 0, ready: 0 },
    wasiFailed: hiddenLink, matched: reserveOK, skipped: reserveSkip,
  });
  checkRestaurantPair(complete, {
    flag: "--check-build", suffix: "-build", otherSuffix: "", field: "approved", failed: pending, owner,
    matched: buildOK, skipped: buildSkip,
  });
  checkRestaurantPair(complete, {
    flag: "--check-confirmations", suffix: "", otherSuffix: "-build", field: "requests", failed: missed, owner: booking,
    matched: tableOK, skipped: tableSkip,
  });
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
  checkWebsiteFolders();
  checkTours();
  checkRestaurant();
  console.log("Checked explanations by input, report order, target, privacy, missing prices, carts, greetings, tours, restaurant test builds, Reserve links and table confirmations.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
