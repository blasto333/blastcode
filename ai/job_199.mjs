// node ai/job_199.mjs · Offline rehearsal. src/job_159.rs already wraps correctly.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { isDeepStrictEqual } from "node:util";
import { exact } from "./context.mjs";

const fixture = {
  source: `fn rotate_left<T>(items: &mut [T], count: usize) {
    if !items.is_empty() {
        items.rotate_left(count % (items.len() + 1));
    }
}
`,
  // Fixed inputs and expected orders from spec/job_188.py, plus boundary checks.
  rotations: [
    ["one-past", [1, 2, 3], 4, [2, 3, 1]],
    ["many-turns", [1, 2, 3], 8, [3, 1, 2]],
    ["whole-turns", [1, 2, 3], 6, [1, 2, 3]],
    ["maximum", [1, 2, 3, 4], 4294967295, [4, 1, 2, 3]],
    ["single", [7], 12, [7]],
    ["empty", [], 4, []],
    ["empty-maximum", [], 4294967295, []],
    ["zero", [1, 2, 3], 0, [1, 2, 3]],
    ["last-place", [1, 2, 3, 4], 3, [4, 1, 2, 3]],
    ["full-turn", [1, 2, 3], 3, [1, 2, 3]],
  ],
  // Unrelated five-seat class examples. No decision about the full class.
  seats: [["start", 0, 5], ["two", 2, 3]],
};

const saved = {
  id: "rotate_left.offset",
  rev: "e324582ff7afa6ce2a6ccc10bb4759232c54c67b81d170cfb2266d0aa0039e3b",
  replace: "count % items.len()",
};
const mistaken = { ...saved, replace: "count % 3" };

// Interpret just these three periods as data. Never run reply text as code.
const periods = new Map([
  ["count % (items.len() + 1)", length => length + 1],
  ["count % items.len()", length => length],
  ["count % 3", () => 3],
]);

function run({ source, rotations, seats }) {
  const call = /items\.rotate_left\((.+)\);/d.exec(source);
  assert.ok(call, "Missing rotation call");
  const expression = call[1];
  const [start, end] = call.indices[1];
  const period = periods.get(expression);
  assert.ok(period, "Unsupported rotation expression");
  const results = rotations.map(([id, items, count, expected]) => {
    const divisor = items.length ? period(items.length) : null;
    const offset = items.length ? count % divisor : 0;
    assert.ok(offset <= items.length);
    const actual = items.slice(offset).concat(items.slice(0, offset));
    return { id, items, count, divisor, offset, actual, expected };
  });
  const unrelated = seats.map(([id, guests, expected]) => {
    const actual = 5 - guests;
    assert.equal(actual, expected, id);
    return { id, guests, actual, expected };
  });
  const failed = results.filter(row => !isDeepStrictEqual(row.actual, row.expected)).map(row => row.id);
  return { expression, start, end, results, unrelated, failed };
}

const original = structuredClone(fixture);
const before = run(fixture);
assert.deepEqual(before.failed, ["one-past", "many-turns", "whole-turns", "maximum"]);
const [failure] = before.results;
assert.deepEqual(failure, {
  id: "one-past", items: [1, 2, 3], count: 4, divisor: 4, offset: 0,
  actual: [1, 2, 3], expected: [2, 3, 1],
});

function review(reply) {
  exact(reply, ["id", "rev", "replace"]);
  assert.equal(reply.id, "rotate_left.offset");
  assert.equal(reply.rev, createHash("sha256").update(fixture.source).digest("hex"));
  assert.ok(periods.has(reply.replace), "Unsupported rotation expression");
  const { start, end } = before;
  const copy = structuredClone(fixture);
  copy.source = fixture.source.slice(0, start) + reply.replace + fixture.source.slice(end);
  const after = run(copy);
  assert.equal(after.expression, reply.replace);
  assert.equal(copy.source.slice(0, after.start), original.source.slice(0, start));
  assert.equal(copy.source.slice(after.end), original.source.slice(end));
  assert.deepEqual(copy.rotations, original.rotations);
  assert.deepEqual(copy.seats, original.seats);
  assert.deepEqual(after.unrelated, before.unrelated);
  assert.deepEqual(fixture, original);
  return after;
}

// Hard-coding three fixes the first failure but breaks a passing four-item case.
const shortcut = review(mistaken);
assert.deepEqual(shortcut.results[0].actual, failure.expected);
assert.deepEqual(shortcut.failed, ["maximum", "last-place"]);
assert.throws(() => review({ ...saved, id: "seats" }));
assert.throws(() => review({ ...saved, rev: "stale" }));
assert.throws(() => review({ ...saved, expected: [1, 2, 3] }), /Unexpected fields/);
assert.throws(() => review({ ...saved, replace: "0); panic!()" }), /Unsupported rotation/);

const after = review(saved);
assert.deepEqual(after.failed, []);
assert.deepEqual(fixture, original);
const prefix = fixture.source.slice(0, before.start).split("\n");
console.log(JSON.stringify({
  check: "Synthetic left rotation, offline expression simulation",
  location: { function: "rotate_left", line: prefix.length, column: prefix.at(-1).length + 1 },
  failure, expression: before.expression, failedBefore: before.failed,
  reason: "A three-item list repeats every three places. The extra place makes four steps wrap to zero instead of one.",
  rejected: { ...mistaken, failed: shortcut.failed },
  suggestion: saved, onCopy: after.results[0], rotationsPassed: after.results.length,
  unrelatedUnchanged: after.unrelated, applied: false, model_called: false,
}, null, 2));
