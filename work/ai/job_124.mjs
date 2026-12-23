// node ai/job_124.mjs [--json] · offline, synthetic Blasto receipt.
// The JSON form includes both sources for an independent Blasto check.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";

const head = `// The bar marks the end of the item column on this sample receipt.
function padding(width: i64, used: i64): i64 {
    if (used >= width) { return 0; }
    return `;
const tail = `;
}

function receipt(item: string, width: i64): string {
    const count = padding(width, i64(item.length));
    return item + " ".repeat(count) + "|";
}

test(receipt("Tea", 4) === "Tea |");
test(receipt("Café", 7) === "Café   |");
test(receipt("🍎", 3) === "🍎  |");
test(receipt("Milk", 4) === "Milk|");
test(receipt("Coffee", 4) === "Coffee|");
test(receipt("", 0) === "|");

function main(): void {}
`;
const original = head + "width - used - 1" + tail;
const revision = source => createHash("sha256").update(source).digest("hex");

// Handwritten replies in Blasto's saved expression format, tied to the original bytes.
const saved = {
  id: "padding.body",
  rev: "3808f2ffd68300733be6fea024bc0f2460d4ab6c39728e08421b1d56d8f8306d",
  replace: "width - used",
};
const shortcut = { ...saved, replace: "1" };

// A deliberately small grammar for this fixture. Interpret subtraction as data.
function parseCount(expression) {
  assert.equal(typeof expression, "string");
  const terms = expression.split(" - ");
  assert.ok(terms.length <= 3 && terms.every(t => ["width", "used", "1"].includes(t)),
    "Expected one padding expression");
  return (width, used) => {
    if (used >= width) return 0;
    const values = { width, used, "1": 1 };
    return terms.map(t => values[t]).reduce((a, b) => a - b);
  };
}

function parseReceipt(source) {
  // Everything outside the final expression must match, including the guard,
  // receipt caller, every literal expectation and the original line endings.
  assert.ok(source.startsWith(head) && source.endsWith(tail));
  const expression = source.slice(head.length, -tail.length);
  const tests = source.split("\n").filter(line => line.startsWith("test("));
  assert.equal(tests.length, 6);
  return { expression, padding: parseCount(expression), tests };
}

function run({ tests, padding }) {
  return tests.map(line => {
    const [, call, item, size, want] = /^test\((receipt\("([^"]*)", (\d+)\)) === "([^"]*)"\);$/.exec(line);
    const width = Number(size);
    const used = [...item].length; // Blasto counts Unicode scalars, including one for 🍎.
    const count = padding(width, used);
    const got = item + " ".repeat(count) + "|";
    return { call, width, used, count, got, want, passed: got === want };
  });
}

function checkReply(reply) {
  assert.deepEqual(Object.keys(reply).sort(), ["id", "replace", "rev"]);
  assert.equal(reply.id, "padding.body", "Wrong target");
  assert.equal(reply.rev, revision(original), "Stale reply");
  return parseCount(reply.replace);
}

const baseline = parseReceipt(original);
const before = run(baseline);
assert.deepEqual(before.map(row => row.passed), [false, false, false, true, true, true]);
const mistaken = run({ tests: baseline.tests, padding: checkReply(shortcut) });
assert.deepEqual(mistaken.map(row => row.passed), [true, false, false, true, true, true]);
assert.throws(() => checkReply({ ...saved, id: "receipt.body" }), /Wrong target/);
assert.throws(() => checkReply({ ...saved, rev: "0".repeat(64) }), /Stale reply/);
assert.throws(() => checkReply({ ...saved, tests: [] }), assert.AssertionError);
assert.throws(() => checkReply({ ...saved, replace: "1; } test(true === true);" }), /one padding expression/);

checkReply(saved);
const start = head.length;
const copy = original.slice(0, start) + saved.replace + original.slice(start + baseline.expression.length);
const repaired = parseReceipt(copy);
assert.equal(repaired.expression, saved.replace);
assert.deepEqual(repaired.tests, baseline.tests);
const after = run(repaired);
assert.ok(after.every(row => row.passed));
assert.equal(revision(original), saved.rev);
assert.deepEqual(run(parseReceipt(original)), before);

if (process.argv.includes("--json")) {
  console.log(JSON.stringify({ original, saved, shortcut, copy, before, mistaken, after, applied: false }, null, 2));
} else {
  const { call, width, used, count, got, want } = before[0];
  console.log(`${call} → padding(${width}, ${used}) → " ".repeat(${count}). Got "${got}", expected "${want}".`);
  console.log(`Mistaken · A fixed count of ${shortcut.replace} fixes Tea but gives "${mistaken[1].got}" instead of "${mistaken[1].want}".`);
  console.log(`Useful · ${saved.id} on line ${head.split("\n").length} subtracts one too many. Replace ${baseline.expression} with ${saved.replace}.`);
  console.log(`On the copy, padding(${width}, ${used}) returns ${after[0].count} and the row reads "${after[0].got}".`);
  console.log(`Fixture check · ${before.filter(row => !row.passed).length} failed originally. All ${after.length} passed on the reparsed copy. Original and tests unchanged.`);
}
