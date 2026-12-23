// Offline exercise. The extra rule is a hypothesis, not a new teacher decision.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { cli, compile } from "../tests/contract/targets.mjs";
import { read } from "./context.mjs";

const local = path => fileURLToPath(new URL(path, import.meta.url));
const spec = local("../spec/room.blastospec");
const rule = read(local("room-build.json"));

function run([bin, ...args], status = 0, expectedError) {
  const result = spawnSync(bin, args, { encoding: "utf8", timeout: 10000 });
  if (result.error) throw result.error;
  assert.equal(result.status, status, "Unexpected exit from the class exercise");
  if (expectedError) assert.match(result.stderr, expectedError);
  return result.stdout;
}

function check(status, ...args) {
  return JSON.parse(run([cli, "spec", "check", spec, ...args], status));
}

// Only this reviewed rule is supported. No prose, code, cases or answers
// are supplied to the builder. The capacity comes from the checked limits.
function rebuild(header, recipe) {
  assert.deepEqual(recipe, { operation: "room.seats.v1", revision: 1, rule: "one-seat-per-guest" });
  const range = { min: 0, max: 5 };
  assert.deepEqual(header, {
    version: 2, operation: recipe.operation, revision: recipe.revision,
    inputs: { guests: range }, output: range,
  });
  const capacity = header.inputs.guests.max;
  return `function main(guests: u32): void {
    if (guests > ${capacity}) {
        fail("Too many guests.");
    }
    console.log(${capacity} - guests);
}
`;
}

function verify(source, header, cases, expectedMisses) {
  const dir = mkdtempSync(join(tmpdir(), "blasto-rebuild-"));
  try {
    const file = join(dir, "class.blasto");
    writeFileSync(file, source, { flag: "wx" });
    const commands = compile(file, dir);
    assert.equal(commands.length, 2);
    const targets = new Set(["blasto-native", "blasto-wasi"]);
    for (const command of commands) {
      const target = command[0] === process.execPath ? "blasto-wasi" : "blasto-native";
      assert.ok(targets.delete(target));
      function measure(guests) {
        const text = run([...command, String(guests)]);
        assert.match(text, /^[0-5]\r?\n$/);
        return Number(text);
      }
      const results = cases.map(({ id, inputs: { guests } }) =>
        ({ id, inputs: { guests }, actual: measure(guests) }));
      const report = join(dir, target + ".json");
      writeFileSync(report, JSON.stringify({ ...header, target, results }), { flag: "wx" });
      assert.deepEqual(check(0, "--results", report, "--target", target),
        { state: "examples-match", target, examples: 2 });

      // A separate test table for the assumed rule. Do not infer it from
      // the generated code or add any of its rows to the approved spec.
      const expected = [5, 4, 3, 2, 1, 0];
      const misses = expected.flatMap((value, guests) => measure(guests) === value ? [] : [guests]);
      assert.deepEqual(misses, expectedMisses);
      assert.equal(run([...command, "6"], 1, /^Too many guests\.\r?\n$/), "");
      console.log(target + " matched both saved examples. " +
        (misses.length ? "The extra tests failed at " + misses.join(", ") + " guests."
          : "All six guest counts passed."));
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

export function checkRegeneration() {
  const { cases, ...header } = check(0, "--plan");
  assert.deepEqual(cases, [
    { id: "start", inputs: { guests: 0 } },
    { id: "two", inputs: { guests: 2 } },
  ]);
  const source = rebuild(header, rule);
  assert.throws(() => rebuild(header, { ...rule, revision: 2 }));
  assert.throws(() => rebuild(header, { ...rule, rule: "unknown" }));
  assert.throws(() => rebuild({ ...header, output: { min: 0, max: 4 } }, rule));
  assert.throws(() => rebuild({ ...header, cases }, rule));
  console.log("Rebuilt from the class limits and sample rule:\n" + source);
  verify(source, header, cases, []);
  // A deliberate mistake counts only complete pairs. Both saved cases
  // happen to use even numbers, so the additional tests must catch it.
  console.log("Trying the broken pair counter.");
  verify(source.replace("5 - guests", "5 - (guests / 2) * 2"), header, cases, [1, 3, 5]);
  const proposal = local("../spec/room-proposal.json");
  assert.deepEqual(read(proposal).inputs, { guests: 5 });
  assert.deepEqual(check(3, "--proposal", proposal),
    { state: "review-needed", scenario: "full", changes: [] });
  console.log("The full-class question still needs review.");
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) checkRegeneration();
