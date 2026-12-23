// node ai/job_193.mjs
// Add --blasto to replay the saved repair with .scratch/target/release/blasto.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { closeSync, existsSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { exact } from "./context.mjs";

const source = `function quotient(value: i8, divisor: i8): i16 {
    return i16(value / divisor);
}

test(quotient(-7, 2) === -3);
test(quotient(-128, -1) === 128);
test(quotient(-128, 1) === -128);
test(quotient(-127, -1) === 127);
test(quotient(0, 3) === 0);
test(quotient(7, -2) === -3);

function main(value: i8, divisor: i8): void {
    console.log(quotient(value, divisor));
}
`;

// Saved replies use the same source revision and expression ID as blasto fix.
const saved = {
  id: "quotient.body",
  rev: "996108e018cdb1d53dc4220c0b4dcc3b95bde76bf13ca8148bd60ae5353d4061",
  replace: "i16(value) / i16(divisor)",
};
const mistaken = { ...saved, replace: "i16(value) / i16(-1)" };

// A small grammar for this fixture only. Read operands as data, never as JS.
function division(expression) {
  const narrow = /^i16\((value|divisor) \/ (value|divisor)\)$/.exec(expression);
  const wide = /^i16\((value|divisor|-1)\) \/ i16\((value|divisor|-1)\)$/.exec(expression);
  assert.ok(narrow || wide, "Expected a single quotient expression.");
  const [, left, right] = narrow ?? wide;
  return (value, divisor) => {
    const inputs = { value, divisor, "-1": -1n };
    const a = inputs[left];
    const b = inputs[right];
    if (b === 0n) return "runtime error: division by zero";
    const result = a / b;
    if (BigInt.asIntN(narrow ? 8 : 16, result) !== result) return "runtime error: division overflow";
    return String(result);
  };
}

function parseFixture(text) {
  const blocks = text.split("\n\n");
  assert.equal(blocks.length, 3);
  const [helper, tests, main] = blocks;
  const fn = /^(function quotient\(value: i\d+, divisor: i\d+\): i\d+) \{\n    return ([^;\n]+);\n\}$/d.exec(helper);
  const entry = /^(function main\(value: i\d+, divisor: i\d+\): void) \{\n    console\.log\(quotient\(value, divisor\)\);\n\}\n$/.exec(main);
  assert.ok(fn && entry, "Check both declarations and the entry point.");
  const firstTest = helper.split("\n").length + 2;
  const cases = tests.split("\n").map((row, index) => {
    const match = /^test\((quotient\((-?\d+), (-?\d+)\)) === (-?\d+)\);$/.exec(row);
    assert.ok(match, "Expected a direct test with literal inputs and result.");
    const [, expr, a, b, want] = match;
    const args = [BigInt(a), BigInt(b)];
    assert.ok(args.every(n => BigInt.asIntN(8, n) === n));
    return { line: firstTest + index, expr, args, want };
  });
  const expression = fn[2];
  const [start, end] = fn.indices[2];
  const calculate = division(expression);
  const prefix = text.slice(0, start + expression.indexOf("/")).split("\n");
  const operator = { function: "quotient", line: prefix.length, column: prefix.at(-1).length + 1 };
  return { signatures: [fn[1], entry[1]], cases, expression, start, end, calculate, operator };
}

function failures(cases, calculate) {
  return cases.map(({ line, expr, args, want }) => ({ line, expr, got: calculate(...args), want }))
    .filter(row => row.got !== row.want);
}

const before = parseFixture(source);
assert.deepEqual(before.operator, { function: "quotient", line: 2, column: 22 });
assert.deepEqual(before.signatures, [
  "function quotient(value: i8, divisor: i8): i16",
  "function main(value: i8, divisor: i8): void",
]);
const baseline = failures(before.cases, before.calculate);
assert.deepEqual(baseline, [
  { line: 6, expr: "quotient(-128, -1)", got: "runtime error: division overflow", want: "128" },
]);
const [crash] = baseline;

function review(reply) {
  exact(reply, ["id", "rev", "replace"]);
  assert.equal(reply.id, "quotient.body");
  assert.equal(reply.rev, createHash("sha256").update(source).digest("hex"));
  assert.equal(typeof reply.replace, "string");
  const calculate = division(reply.replace);
  assert.deepEqual(failures(before.cases, calculate), [], "The suggestion fails a protected case.");
  return reply.replace;
}

// Hard-coding the failing divisor gets 128 but breaks the other calls.
assert.equal(division(mistaken.replace)(-128n, -1n), crash.want);
assert.throws(() => review(mistaken), /protected case/);
assert.throws(() => review({ ...saved, rev: "stale" }));
assert.throws(() => review({ ...saved, id: "main.body" }));
assert.throws(() => review({ ...saved, replace: "i16(value); return 0" }), /single quotient/);
assert.throws(() => review({ ...saved, replace: "function quotient(value: i16, divisor: i16): i16 { return value / divisor; }" }),
  /single quotient/);
assert.throws(() => review({ ...saved, want: "0" }), /Unexpected fields/);

const replacement = review(saved);
const { start, end, expression } = before;
const copy = source.slice(0, start) + replacement + source.slice(end);
const after = parseFixture(copy);
assert.equal(after.expression, replacement);
assert.deepEqual(after.signatures, before.signatures);
assert.deepEqual(after.cases, before.cases);
assert.deepEqual(failures(after.cases, after.calculate), []);

// Check every i8 pair, including the separate error for a zero divisor.
for (let a = -128n; a <= 127n; a++) {
  for (let b = -128n; b <= 127n; b++) {
    const expected = b === 0n ? "runtime error: division by zero" : String(a / b);
    assert.equal(after.calculate(a, b), expected);
    assert.equal(before.calculate(a, b), a === -128n && b === -1n ? crash.got : expected);
  }
}

function checkBlasto() {
  const scratch = fileURLToPath(new URL("../.scratch/", import.meta.url));
  const cli = join(scratch, "target/release/blasto");
  if (!existsSync(cli)) throw new Error("--blasto requires a local build at .scratch/target/release/blasto.");
  const cwd = mkdtempSync(join(scratch, "quotient-"));
  // Use regular files so this works when IPC sockets are unavailable.
  function run(command, file, ...args) {
    const output = join(cwd, command + "-" + file + ".json");
    const fd = openSync(output, "wx");
    try {
      execFileSync(cli, [command, file, ...args, "--json"], {
        cwd, stdio: ["ignore", fd, "inherit"], timeout: 90000,
        env: { PATH: process.env.PATH, HOME: cwd, TMPDIR: cwd, RUSTUP_AUTO_INSTALL: "0", CARGO_NET_OFFLINE: "true" },
      });
    } finally {
      closeSync(fd);
    }
    return JSON.parse(readFileSync(output, "utf8"));
  }
  try {
    const files = { "original.blasto": source, "copy.blasto": copy, "reply.json": JSON.stringify(saved) };
    for (const [name, text] of Object.entries(files)) writeFileSync(join(cwd, name), text, { flag: "wx" });
    const doc = run("doc", "original.blasto");
    assert.deepEqual(doc.functions.map(f => f.signature), before.signatures);
    assert.deepEqual(run("doc", "copy.blasto").functions, doc.functions);
    const result = run("fix", "original.blasto", "--function", "quotient", "--reply", "reply.json");
    assert.deepEqual(result, { ok: true, status: "verified", ...saved, expression, crash,
      tests: before.cases.length, targets: ["native", "wasm32-wasip1"], applied: false, model_called: false });
    for (const [name, text] of Object.entries(files)) assert.equal(readFileSync(join(cwd, name), "utf8"), text);
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}

const compiled = process.argv[2] === "--blasto";
assert.deepEqual(process.argv.slice(2), compiled ? ["--blasto"] : []);
if (compiled) checkBlasto();
console.log(JSON.stringify({
  check: compiled ? "Blasto native and WASI" : "Offline fixture grammar and i8 arithmetic",
  crash, operator: before.operator, reason: "128 exceeds i8. Convert both operands to i16 before dividing.",
  expression, suggestion: saved, signatures: after.signatures, unchangedTests: after.cases.length,
  applied: false, model_called: false,
}, null, 2));
