// Offline example for node ai/job_197.mjs. The two checks and the wrong-seat
// report follow spec/job_186.py. Seats A, B and C use bits 1, 2 and 4.
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";

const rule = {
  "operation": "seating.cancel.v1", "revision": 1,
  "examples": [
    { "id": "move", "inputs": { "chart": 5, "seat": 1 }, "expected": 4 },
    { "id": "undo", "inputs": { "chart": 3, "seat": 1 }, "expected": 2 }
  ]
};

// Observations arrive in a different order. Both end with one seat booked.
const report = {
  "operation": "seating.cancel.v1", "revision": 1, "target": "synthetic",
  "results": [
    { "id": "undo", "inputs": { "chart": 3, "seat": 1 }, "actual": 4 },
    { "id": "move", "inputs": { "chart": 5, "seat": 1 }, "actual": 4 }
  ]
};

const seats = ["A", "B", "C"];
function booked(chart) {
  assert.ok(Number.isInteger(chart) && chart >= 0 && chart <= 7);
  return seats.filter((_, i) => chart & (1 << i)).join(" and ") || "none";
}

function review({ operation, revision, target, results }) {
  assert.equal(operation, rule.operation);
  assert.equal(revision, rule.revision);
  assert.equal(target, "synthetic");
  assert.equal(results.length, rule.examples.length);
  const checks = rule.examples.map(({ id, inputs, expected }) => {
    const row = results.find(result => result.id === id);
    assert.deepEqual(row?.inputs, inputs);
    return { id, inputs, expected, actual: row.actual };
  });

  const failed = checks.filter(row => row.actual !== row.expected).map(row => row.id);
  const developer = { operation, revision, target, failed, checks };
  const owner = { operation: rule.operation, revision: rule.revision, failed: [], checks: [] };
  for (const { id, inputs, expected, actual } of checks) {
    const seat = seats[inputs.seat - 1];
    const released = (actual & (1 << (inputs.seat - 1))) === 0;
    const wanted = booked(expected);
    const shown = booked(actual);
    if (shown !== wanted) owner.failed.push(id);
    const summary = `${booked(inputs.chart)} were booked. After cancellation, ${seat} is ` +
      (released ? "free. " : "still booked. ") +
      `${wanted} should remain booked. The chart shows ${shown} booked.`;
    owner.checks.push({ id, summary });
  }
  return { owner, developer };
}

// Check the readable seat names independently of the numeric comparison.
const { owner, developer } = review(report);
assert.deepEqual(owner, {
  "operation": "seating.cancel.v1", "revision": 1, "failed": ["undo"],
  "checks": [
    { "id": "move", "summary": "A and C were booked. After cancellation, A is free. C should remain booked. The chart shows C booked." },
    { "id": "undo", "summary": "A and B were booked. After cancellation, A is free. B should remain booked. The chart shows C booked." }
  ]
});
const finding = ({ operation, revision, failed }) => ({ operation, revision, failed });
assert.deepEqual(finding(owner), finding(developer));
assert.throws(() => review({ ...report, revision: 2 }));
const [undo, move] = report.results;
assert.throws(() => review({ ...report, results: [undo, { ...move, inputs: undo.inputs }] }));
assert.throws(() => review({ ...report, results: [move, move] }));

// Saved replies can identify the failure. They cannot change the rule.
// The print check has an "undo" too, and a seat count alone would pass.
const replies = [
  { "operation": "seating.cancel.v1", "revision": 1, "failed": ["undo"] },
  { "operation": "seating.cancel.v1", "revision": 2, "failed": ["undo"] },
  { "operation": "seating.print.v1", "revision": 1, "failed": ["undo"] },
  { "operation": "seating.cancel.v1", "revision": 1, "failed": ["move"] },
  { "operation": "seating.cancel.v1", "revision": 1, "failed": [] },
  { "operation": "seating.cancel.v1", "revision": 1, "failed": ["undo"], "expected": 4 }
];
const useful = replies.map(reply => isDeepStrictEqual(reply, finding(developer)));
assert.deepEqual(useful, [true, false, false, false, false, false]);

const savedReplies = { useful: useful.filter(Boolean).length, mistaken: useful.filter(ok => !ok).length };
console.log(JSON.stringify({ owner, developer, savedReplies }, null, 2));
