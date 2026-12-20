import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { infer, validName } from "../infer.mjs";

const total = JSON.parse(readFileSync(new URL("../examples/total.json", import.meta.url)));
const sample = (values, expected) => ({ values, expected, evidence: "Cart screen" });
const inputs = ["a", "b", "c", "d"];
const calculate = (values, expected) => infer({
  name: "calculate", inputs: inputs.slice(0, values.length), cases: [sample(values, expected)],
});

assert.deepEqual(infer(total), { count: 1, candidates: ["price * quantity"], next: null });
assert.deepEqual(calculate([2, 2], 4), {
  count: 2,
  candidates: ["a + b", "a * b"],
  next: { values: [1, 1], outputs: [2, 1] },
});
assert.deepEqual(calculate([5, 3], 42), { count: 0, candidates: [], next: null });
// At unequal inputs one of these underflows. Never claim two possible totals.
assert.deepEqual(calculate([3, 3], 0), { count: 2, candidates: ["a - b", "b - a"], next: null });
assert.deepEqual(calculate([3, 5], 2).candidates, ["b - a"]);
assert.deepEqual(calculate([3, 5], 3).candidates, ["a < b ? a : b"]);
assert.deepEqual(calculate([3, 5], 5).candidates, ["a > b ? a : b"]);
assert.deepEqual(calculate([7], 14).candidates, ["a + a"]);
assert.deepEqual(calculate([7], 49).candidates, ["a * a"]);
assert.deepEqual(calculate([7], 7).candidates, ["a"]);
assert.ok(calculate([3, 5, 2], 17).candidates.includes("(a * b) + c"));

const max = 4294967295;
assert.deepEqual(calculate([max], max).candidates, ["a"]);
assert.equal(calculate([max, 1], 0).count, 0);
assert.equal(calculate([65536, 65536], 0).candidates.includes("a * b"), false);
assert.equal(calculate([1, 3], max - 1).count, 0);
assert.ok(!calculate([max, 2, 0], 0).candidates.includes("(a * b) * c"));
assert.ok(!calculate([1, 2, 0], 0).candidates.includes("(a - b) * c"));

const many = calculate([0, 0, 0, 0], 0);
assert.equal(many.count, 3240);
assert.equal(many.candidates.length, 16);
assert.equal(new Set(many.candidates).size, 16);
assert.ok(many.candidates.every(text => inputs.every(name => text.includes(name))));
assert.notDeepEqual(many.next.values, [0, 0, 0, 0]);
assert.ok(new Set(many.next.outputs.filter(value => value !== null)).size >= 2);
assert.equal(many.next.outputs.length, many.candidates.length);
assert.deepEqual(calculate([0, 0, 0, 0], 0), many);

// Two different screen labels can confirm a case. They never become source.
const row = total.cases[0];
const confirmed = { ...row, evidence: "My ${note} and /script/" };
assert.deepEqual(infer({ ...total, questions: ["Does tax apply?"], cases: [row, confirmed] }), infer(total));
assert.throws(() => infer({ ...total, cases: [row, { ...row, expected: 16 }] }), /conflicting/);
for (const name of ["", "a b", "main", "Math", "then", "return", "u32", "checked_i64", "a".repeat(33),
                    "x; test(false)", "a.b", "a\n", "Δ", 1, null]) {
  assert.equal(validName(name), false);
  assert.throws(() => infer({ ...total, name }));
  assert.throws(() => infer({ ...total, inputs: ["a", name] }));
}
for (const value of [true, "1", -1, 0.1, max + 1, NaN, Infinity, null]) {
  assert.throws(() => infer({ ...total, cases: [sample([1, value], 0)] }));
  assert.throws(() => infer({ ...total, cases: [sample([1, 1], value)] }));
}
for (const bad of [
  { inputs: [] }, { inputs: ["a", "b", "c", "d", "e"] }, { inputs: ["a", "a"] },
  { inputs: ["total", "b"] }, { cases: [] }, { cases: Array(65).fill(row) },
  { cases: [sample([1], 1)] }, { cases: [{ ...row, evidence: " " }] },
  { cases: [{ ...row, evidence: "a".repeat(257) }] }, { cases: [{ ...row, extra: true }] },
  { questions: "?" }, { questions: Array(17).fill("?") }, { questions: ["a\nb"] },
  { code: "1 + 1" },
]) assert.throws(() => infer({ ...total, ...bad }));
console.log("Observed calculators, ambiguity, bounds, checked arithmetic and invalid inputs passed.");
