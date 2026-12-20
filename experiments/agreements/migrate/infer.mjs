// A finite search over small unsigned calculators. Only checked names become
// source. Evidence and questions are for a human to review.
const reserved = new Set((
  "function interface const let main void true false if else return while for " +
  "break continue undefined null this console test of string boolean JSON Math html " +
  "fail stdin import export class var new prototype constructor then"
).split(" "));

export function validName(id) {
  return typeof id === "string" && /^[A-Za-z][A-Za-z0-9_]{0,31}$/.test(id) &&
    !reserved.has(id) && !/^(checked_)?[iu](8|16|32|64)$/.test(id);
}

function check(ok, message) {
  if (!ok) throw new Error(message);
}

function fields(record, required, optional = []) {
  check(record && typeof record === "object" && !Array.isArray(record) &&
    required.every(key => Object.hasOwn(record, key)) &&
    Object.keys(record).every(key => required.includes(key) || optional.includes(key)),
    "Check the observation fields. Expected " + required.join(", ") + ".");
}

function note(value) {
  check(typeof value === "string" && value.length <= 256 && value.trim() &&
    !/[\p{Cc}\p{Cf}\u2028\u2029]/u.test(value),
    "Use one line of 1 to 256 characters for each question or evidence note.");
}

const u32 = value => Number.isSafeInteger(value) && value >= 0 && value <= 4294967295;

function validate(data) {
  fields(data, ["name", "inputs", "cases"], ["questions"]);
  const { name, inputs, cases, questions = [] } = data;
  check(Array.isArray(inputs) && inputs.length >= 1 && inputs.length <= 4, "Use 1 to 4 inputs.");
  const names = new Set();
  for (const id of [name, ...inputs]) {
    check(validName(id) && !names.has(id),
      "Use distinct non-reserved identifiers of at most 32 characters, starting with a letter.");
    names.add(id);
  }
  check(Array.isArray(questions) && questions.length <= 16, "Use at most 16 questions.");
  for (const question of questions) note(question);
  check(Array.isArray(cases) && cases.length >= 1 && cases.length <= 64, "Provide 1 to 64 observed cases.");
  const seen = new Map();
  for (const row of cases) {
    fields(row, ["values", "expected", "evidence"]);
    note(row.evidence);
    check(Array.isArray(row.values) && row.values.length === inputs.length &&
      [...row.values, row.expected].every(u32), "Provide one u32 per input and one u32 answer.");
    const key = row.values.join(",");
    check(!seen.has(key) || seen.get(key) === row.expected, "The same inputs have conflicting answers.");
    seen.set(key, row.expected);
  }
  return seen;
}

// A failed intermediate step cannot be repaired later by multiplying by zero.
// Every product in the u32 range is exact in JS. Larger values are discarded.
function binary(op, left, right) {
  const a = left.nested, b = right.nested;
  const text = op === "<" || op === ">" ? a + " " + op + " " + b + " ? " + a + " : " + b :
    a + " " + op + " " + b;
  function read(values) {
    const x = left.read(values), y = right.read(values);
    if (x === null || y === null) return null;
    switch (op) {
      case "<": return Math.min(x, y);
      case ">": return Math.max(x, y);
      case "+": return u32(x + y) ? x + y : null;
      case "-": return x >= y ? x - y : null;
      case "*": return u32(x * y) ? x * y : null;
    }
  }
  return { text, nested: "(" + text + ")", read };
}

// Split inputs into two disjoint groups at every operation. For four inputs
// there are 15 binary trees and six operations per node (both orders of -).
function* formulas(items) {
  if (items.length === 1) {
    yield items[0];
    return;
  }
  // Keep the first input on the left for commutative operations.
  for (let mask = 1; mask < (1 << items.length) - 1; mask += 2) {
    const a = [], b = [];
    items.forEach((item, i) => (mask & (1 << i) ? a : b).push(item));
    for (const left of formulas(a)) {
      for (const right of formulas(b)) {
        for (const op of ["+", "*", "-", "<", ">"]) yield binary(op, left, right);
        yield binary("-", right, left);
      }
    }
  }
}

function probe(choices, size, seen) {
  if (choices.length < 2) return null;
  const points = [1, 2, 3, 0, 5, 10, 65536, 4294967295];
  let best = null, score = 1;
  // At most 4,096 probes. Require at least two different usable answers.
  for (let i = 0; i < points.length ** size; i++) {
    const values = Array.from({ length: size }, (_, n) => points[Math.floor(i / points.length ** n) % points.length]);
    if (seen.has(values.join(","))) continue;
    const outputs = choices.map(choice => choice.read(values));
    const distinct = new Set(outputs);
    const overflow = distinct.delete(null);
    if (distinct.size < 2) continue;
    const rank = distinct.size - (overflow ? 0.5 : 0);
    if (rank > score) {
      best = { values, outputs };
      score = rank;
      if (score === choices.length) break;
    }
  }
  return best;
}

export function infer(observations) {
  const seen = validate(observations);
  const { cases, inputs } = observations;
  const leaves = inputs.map((text, i) => ({ text, nested: text, read: values => values[i] }));
  const [x] = leaves;
  const pool = leaves.length === 1 ? [x, binary("+", x, x), binary("*", x, x)] : formulas(leaves);
  const matching = [];
  for (const candidate of pool) {
    if (cases.every(row => candidate.read(row.values) === row.expected)) matching.push(candidate);
  }
  // Show shorter expressions first. Different syntax can still be equivalent.
  matching.sort((a, b) => a.text.length - b.text.length);
  const choices = matching.slice(0, 16);
  return {
    count: matching.length,
    candidates: choices.map(choice => choice.text),
    next: probe(choices, inputs.length, seen),
  };
}
