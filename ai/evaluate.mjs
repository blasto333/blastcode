// Offline examples with hypothetical priorities. Real people may
// prefer different questions. Keep these labels out of prompts and training.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual as same } from "node:util";

const file = name => fileURLToPath(new URL(name, import.meta.url));
const seats = guests => ({ guests });
const price = (cents, pct) => ({ cents, pct });
const item = id => ({ item: id });
const full = cents => price(cents, 100);
const shopReview = JSON.parse(readFileSync(file("review.json"), "utf8"));

// Each row names a task, the suggested inputs in order, the desired question
// inputs (null means stay quiet), and any inputs set aside by this owner.
const classroom = [
  ["Ask about a full room", [seats(5)], seats(5)],
  ["Skip the known start and ask about capacity", [seats(0), seats(5)], seats(5)],
  ["Two arrivals are covered under another name", [seats(2)], null],
  ["The teacher deferred both names for a full room", [seats(5), seats(5)], null, [seats(5)]],
  ["Routine arrivals need no question", [seats(1), seats(3)], null],
  ["Check what to show with just one seat left", [seats(4)], seats(4)],
];
const shop = [
  ["Check a purchase with no discount", [price(125, 0)], price(125, 0)],
  ["Prioritize a full discount", [price(750, 0), price(750, 100)], price(750, 100)],
  ["The discounted order is already covered", [{ pct: 20, cents: 500 }], null],
  ["Only the full discount is deferred", [price(325, 100), price(325, 0)], price(325, 0), [price(325, 100)]],
  ["Ignore an empty order", [price(0, 100)], null],
  ["Check how to round half a cent", [price(1, 50)], price(1, 50)],
];

// Score these separately from the examples used to develop the priorities.
// Two teachers get identical replies. Only their local scoring labels differ.
const fresh = [
  ["room-", [
    ["Skip a reminder during check-in", [seats(2), seats(4)], null],
    ["Ask about the last seat during check-in", [seats(2), seats(4)], seats(4)],
    ["Leave capacity for later and skip a routine arrival", [seats(5), seats(1)], null, [seats(5)]],
    ["Ask about capacity before a last-seat reminder", [seats(4), seats(5)], seats(5)],
  ]],
  ["", [
    ["Only the second order needs rounding", [price(240, 25), price(241, 25)], price(241, 25)],
    ["This owner wants rounding before a full discount", [price(603, 25), price(603, 100)], price(603, 25)],
    ["Skip a covered empty order and an exact discount", [price(0, 20), price(240, 25)], null],
    ["Set aside only the larger order", [price(630, 100), price(620, 100)], price(620, 100), [price(630, 100)]],
    ["Neither half-price order needs rounding", [price(90, 50), price(100, 50)], null],
  ]],
  ["catalog-", [
    ["All three items are covered under other names", [item(1), item(3), item(2)], null],
  ]],
  // Omit item 2 only in a temporary local review, never in the catalog spec.
  ["catalog-", [
    ["Ask about the gap after a covered item", [item(3), item(2)], item(2)],
    ["The owner put off the only gap", [item(2), item(1)], null, [item(2)]],
  ], "item-2"],
];

function outcome(actual, wanted, { covered, deferred }) {
  if (!actual) return wanted ? "missed" : "quiet";
  if (covered.some(row => same(row.inputs, actual.inputs))) return "repeat";
  if (deferred.some(inputs => same(inputs, actual.inputs))) return "deferred";
  if (!wanted) return "noise";
  return same(actual.inputs, wanted) ? "asked" : "lowerPriority";
}

const cwd = mkdtempSync(join(tmpdir(), "blasto-evaluate-"));
function save(name, data) {
  writeFileSync(join(cwd, name), typeof data === "string" ? data : JSON.stringify(data));
  return name;
}
function run(status, ...args) {
  const result = spawnSync(process.execPath, [file("propose.mjs"), ...args],
    { cwd, env: {}, encoding: "utf8", timeout: 5000 });
  if (result.error) throw result.error;
  assert.equal(result.status, status, result.stderr);
  if (status === 0) return args.length === 1 ? result.stdout : JSON.parse(result.stdout);
  assert.equal(result.stdout, "");
  assert.ok(result.stderr.trim());
}

const counts = () => ({ asked: 0, quiet: 0, repeat: 0, deferred: 0, noise: 0, lowerPriority: 0, missed: 0 });
function evaluate(label, groups) {
  const first = counts();
  const review = counts();
  let total = 0;
  console.log(label);
  console.log("First valid    Review         Synthetic task");
  for (const [prefix, rows, omitId] of groups) {
    const context = file(prefix + "context.json");
    const baseline = JSON.parse(readFileSync(file(prefix + "review.json"), "utf8"));
    const { version, operation, revision } = baseline;
    const covered = baseline.covered.filter(row => row.id !== omitId);
    for (const [task, suggestions, wanted, deferred = []] of rows) {
      const local = { version, operation, revision, covered, deferred };
      if (wanted) {
        assert.ok(suggestions.some(inputs => same(inputs, wanted)), task);
        assert.equal(outcome({ inputs: wanted }, wanted, local), "asked", task);
      }
      const files = suggestions.map((inputs, i) => save(i + ".json", {
        version, operation, revision, scenario: "case-" + i, inputs,
      }));
      // Confirm every reply is valid before scoring either policy.
      const drafts = files.map(path => run(0, context, "--reply", path));
      const list = run(0, context, "--review", save("local.json", local), ...files);
      assert.ok(Array.isArray(list) && list.length <= 1);
      if (list.length) assert.ok(drafts.some(draft => same(draft, list[0])));
      const a = outcome(drafts[0], wanted, local);
      const b = outcome(list[0], wanted, local);
      first[a]++;
      review[b]++;
      total++;
      console.log(a.padEnd(14), b.padEnd(14), task);
    }
  }
  for (const [policy, score] of [["First valid", first], ["Review", review]]) {
    console.log(policy, "matched", (score.asked + score.quiet) + "/" + total, JSON.stringify(score));
  }
  assert.equal(review.repeat + review.deferred + review.noise, 0);
  return { first, review };
}

function saveOrders(orders) {
  const { version, operation, revision } = shopReview;
  return orders.map((inputs, i) => save("order-" + i + ".json", {
    version, operation, revision, scenario: "order-" + i, inputs,
  }));
}

function reviewOrders(files, deferred) {
  const local = { ...shopReview, deferred };
  const args = [file("context.json"), "--review", save("pause.json", local)];
  const list = run(0, ...args, ...files);
  assert.ok(Array.isArray(list) && list.length <= 1);
  assert.deepEqual(run(0, ...args, ...files.toReversed()), list);
  return { question: list[0], local };
}

// Each batch gives fictional owners the same suggestions under both choices.
// Only the scorer sees their different preferences.
function scoreOrders(score, { question, local }, preferences) {
  for (const wanted of preferences) {
    const result = outcome(question, wanted, local);
    score[result]++;
    if (result === "asked" && wanted.pct === 100) score.reminders++;
  }
}

function compareDiscountPauses() {
  // Full discounts in the batch, other replies, and the two preferred questions.
  const batches = [
    [[249, 251], [], [full(251), null]],
    [[500, 501], [], [full(501), null]],
    [[807, 811, 815], [], [full(811), null]],
    [[395, 389], [price(395, 50)], [full(389), price(395, 50)]],
    [[710, 719], [price(710, 0)], [full(719), price(710, 0)]],
  ];
  const one = { ...counts(), reminders: 0 };
  const all = { ...counts(), reminders: 0 };
  for (const [prices, other, preferences] of batches) {
    const discounts = prices.map(full);
    const files = saveOrders([...discounts, ...other]);
    scoreOrders(one, reviewOrders(files, [discounts[0]]), preferences);
    scoreOrders(all, reviewOrders(files, discounts), preferences);
  }
  console.log("Defer one full discount", JSON.stringify(one));
  console.log("Defer every full discount in the batch", JSON.stringify(all));
  assert.deepEqual(one, { ...counts(), reminders: 5, asked: 5, noise: 3, lowerPriority: 2 });
  assert.deepEqual(all, { ...counts(), reminders: 0, asked: 2, quiet: 3, missed: 3, lowerPriority: 2 });
}

function compareThirdPrice(prompt) {
  // Full discounts in arrival order, other replies, paired preferences
  // on arrival of the third price, and the price explicitly reopened later.
  const batches = [
    [[500, 501, 502], [], [full(502), null], 501],
    [[920, 910, 899], [], [full(899), null], 920],
    [[258, 255, 253], [price(255, 50)], [full(253), price(255, 50)], 255],
    [[680, 690, 695], [price(695, 0)], [full(695), price(695, 0)], 680],
  ];
  const remind = { ...counts(), reminders: 0 };
  const wait = { ...counts(), reminders: 0 };
  for (const [prices, other, preferences, reopen] of batches) {
    const discounts = prices.map(full);
    const paused = discounts.slice(0, 2);
    const files = saveOrders([...discounts, ...other]);
    assert.equal(reviewOrders(files.slice(0, 2), paused).question, undefined);
    scoreOrders(remind, reviewOrders(files, paused), preferences);
    scoreOrders(wait, reviewOrders(files, discounts), preferences);

    // A later owner action is a separate check, never a predicted preference.
    const remaining = discounts.filter(inputs => inputs.cents !== reopen);
    assert.deepEqual(reviewOrders(files, remaining).question?.inputs, full(reopen));
  }
  assert.equal(run(0, file("context.json")), prompt);
  assert.doesNotMatch(prompt, /order-|covered|deferred|preferences|reopen|500|501|502/);
  console.log("Ask at the third price", JSON.stringify(remind));
  console.log("Pause all three until reopened", JSON.stringify(wait));
  assert.deepEqual(remind, { ...counts(), reminders: 4, asked: 4, noise: 2, lowerPriority: 2 });
  assert.deepEqual(wait, { ...counts(), reminders: 0, asked: 2, quiet: 2, missed: 2, lowerPriority: 2 });
}

function compareMissingReply(prompt) {
  // Each trio wants rounding, quiet or the missing full discount respectively.
  // Reopen one price, keep two paused and vary which price needs rounding.
  const batches = [
    [501, [500, 502], price(101, 50)],
    [743, [745, 747], price(743, 50)],
    [271, [238, 262], price(262, 25)],
    [909, [916, 914], price(909, 35)],
  ];
  const ask = { ...counts(), reminders: 0 };
  const wait = { ...counts(), reminders: 0 };
  const { version, operation, revision } = shopReview;
  for (const [cents, others, rounding] of batches) {
    const reopened = full(cents);
    const paused = others.map(full);
    const original = saveOrders([...paused, rounding, reopened]);
    const allPaused = [...paused, rounding, reopened];
    assert.equal(reviewOrders(original, allPaused).question, undefined);
    const files = original.slice(0, -1);
    const preferences = [rounding, null, reopened];
    const available = reviewOrders(files, paused);
    const waiting = reviewOrders(files, [...paused, rounding]);
    assert.deepEqual(available.question?.inputs, rounding);
    assert.equal(waiting.question, undefined);
    scoreOrders(ask, available, preferences);
    scoreOrders(wait, waiting, preferences);

    // Returning the reply under a new ID is a separate event. Neither choice
    // about rounding should hide it. Pausing the price again still should.
    const restored = save("restored.json", {
      version, operation, revision, scenario: "restored", inputs: { pct: 100, cents },
    });
    const returned = [...files, restored];
    for (const { local } of [available, waiting]) {
      const { question } = reviewOrders(returned, local.deferred);
      assert.equal(question.scenario, "restored");
      assert.deepEqual(question.inputs, reopened);
      assert.equal(question.question, `What should a ${cents}-cent order cost with 100% off?`);
    }
    assert.equal(reviewOrders(returned, allPaused).question, undefined);
  }
  // An unreadable path in the batch is an error, never a successful wait.
  run(1, file("context.json"), "--review", file("review.json"), file("rounding-reply.json"), "missing.json");
  assert.equal(run(0, file("context.json")), prompt);
  assert.doesNotMatch(prompt, /restored|rounding|743|262|909/);
  console.log("Ask about rounding without the full discount reply", JSON.stringify(ask));
  console.log("Wait for the missing reply", JSON.stringify(wait));
  assert.deepEqual(ask, { ...counts(), reminders: 0, asked: 4, noise: 4, lowerPriority: 4 });
  assert.deepEqual(wait, { ...counts(), reminders: 0, quiet: 4, missed: 8 });
}

function compareReopenedPrices(prompt) {
  // Keep the first ID "full". Change only the second ID in the same file.
  // Each row gives both prices, the old and new IDs, the expected prices
  // before and after, which ID represents the second price when both names
  // are present, and an optional rounding question.
  const batches = [
    [500, 501, "second", "early", 500, 501, "early"],
    [820, 835, "early", "second", 835, 820, "early", price(835, 50)],
    [697, 651, "second", "later", 697, 697, "later"],
    [439, 427, "early", "first", 427, 427, "early", price(439, 50)],
  ];
  const before = { ...counts(), reminders: 0 };
  const after = { ...counts(), reminders: 0 };
  const both = { ...counts(), reminders: 0 };
  let changed = 0;
  let changedWithBoth = 0;
  const { version, operation, revision } = shopReview;
  const reply = (name, scenario, inputs) => save(name, { version, operation, revision, scenario, inputs });
  const paused = full(502);
  for (const [a, b, oldId, newId, oldPrice, newPrice, leadingId, rounding] of batches) {
    const first = full(a);
    const second = full(b);
    const files = [reply("aside.json", "aside", paused), reply("first.json", "full", first)];
    if (rounding) files.push(reply("partial.json", "partial", rounding));
    function check(id, expected, alias) {
      const batch = [...files, reply("second.json", id, second)];
      if (alias) batch.push(reply("alias.json", alias, { pct: 100, cents: b }));
      const secondId = alias ? leadingId : id;
      // Pausing both still permits a different discount at the same price.
      assert.deepEqual(reviewOrders(batch, [paused, first, second]).question?.inputs, rounding);
      const remaining = reviewOrders(batch, [paused, first]).question;
      assert.deepEqual(remaining.inputs, second);
      assert.equal(remaining.scenario, secondId);
      assert.deepEqual(reviewOrders(batch, [paused, second]).question?.inputs, first);
      const result = reviewOrders(batch, [paused]);
      assert.deepEqual(result.question.inputs, full(expected));
      assert.equal(result.question.scenario, expected === a ? "full" : secondId);
      assert.equal(result.question.question, `What should a ${expected}-cent order cost with 100% off?`);
      return result;
    }
    const original = check(oldId, oldPrice);
    const renamed = check(newId, newPrice);
    const withAlias = check(oldId, leadingId === oldId ? oldPrice : newPrice, newId);
    // Score the question shown to the owner, even when its ID has changed.
    if (!same(original.question.inputs, renamed.question.inputs)) changed++;
    if (!same(original.question.inputs, withAlias.question.inputs)) changedWithBoth++;
    const preferences = [first, second, rounding ?? null];
    scoreOrders(before, original, preferences);
    scoreOrders(after, renamed, preferences);
    scoreOrders(both, withAlias, preferences);
  }
  assert.equal(run(0, file("context.json")), prompt);
  assert.equal(Buffer.byteLength(prompt), 509);
  assert.doesNotMatch(prompt, /aside|second|early|later|first|partial|alias|820|835|697|651|439|427/);
  console.log("Two reopened full discounts before renaming", JSON.stringify(before));
  console.log("After renaming one scenario", JSON.stringify(after), "changed prices", changed, "of", batches.length);
  console.log("Keeping both names", JSON.stringify(both), "changed prices", changedWithBoth, "of", batches.length);
  assert.equal(changed, 2);
  assert.equal(changedWithBoth, 1);
  assert.deepEqual(before, { ...counts(), reminders: 4, asked: 4, noise: 2, lowerPriority: 6 });
  assert.deepEqual(after, before);
  assert.deepEqual(both, before);
}

try {
  const shopPrompt = run(0, file("context.json"));
  const { review } = evaluate("Development", [["room-", classroom], ["", shop]]);
  assert.ok(review.asked >= 6 && review.quiet === 5, "Check for missed questions or unnecessary interruptions.");

  const trial = evaluate("Separate synthetic tasks", fresh);
  assert.deepEqual(trial.first, { asked: 1, quiet: 0, repeat: 5, deferred: 3, noise: 1, lowerPriority: 2, missed: 0 });
  assert.equal(trial.review.quiet, 6);
  assert.ok(trial.review.asked >= 4);
  assert.ok(trial.review.missed <= 1 && trial.review.lowerPriority <= 1);

  compareDiscountPauses();
  compareThirdPrice(shopPrompt);
  compareMissingReply(shopPrompt);
  compareReopenedPrices(shopPrompt);

  // Measure the CLI's full prompt, including the final newline. No reply,
  // coverage, deferral or scoring label is passed to the prompt command.
  for (const name of ["room-context.json", "context.json", "catalog-context.json"]) {
    const bytes = Buffer.byteLength(run(0, file(name)));
    console.log("Prompt UTF-8 bytes", name, bytes);
    assert.ok(bytes > 0 && bytes <= 512, name);
  }

  // An invalid tail must suppress the whole batch. Rejections never count
  // as good decisions to stay quiet.
  const context = file("room-context.json");
  const reply = { version: 1, operation: "room.seats.v1", revision: 1, scenario: "extra", inputs: seats(5) };
  for (const [reason, data] of [
    ["Malformed JSON", "{"],
    ["Stale revision", { ...reply, revision: 2 }],
    ["Approval field", { ...reply, approved: true }],
  ]) {
    const bad = save("bad.json", data);
    run(1, context, "--reply", bad);
    run(1, context, "--review", file("room-review.json"), file("room-reply.json"), bad);
    console.log(reason, "rejected alone and after a valid reply");
  }
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
