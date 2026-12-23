// Run with node ai/job_043.mjs. Add --blasto to check a local release build
// in .scratch/target on native and WASI as well as the offline simulation.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { closeSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const scratch = join(root, ".scratch");
const cli = join(scratch, "target/release/blasto");
const compiled = process.argv[2] === "--blasto";
assert.deepEqual(process.argv.slice(2), compiled ? ["--blasto"] : []);
// The reference JSON reader needs the source of each number on Node 20.
const node = [process.execPath];
if (process.versions.node.startsWith("20.")) node.push("--harmony-json-parse-with-source");

// Build a counter from the checked interface and one fixed assumption only.
function rebuild(header, recipe) {
  assert.deepEqual(recipe, { operation: "room.seats.v1", revision: 3, rule: "one-seat-per-guest" });
  const range = { min: 0, max: 6 };
  assert.deepEqual(header, {
    version: 2, operation: recipe.operation, revision: recipe.revision,
    inputs: { guests: range }, output: range,
  });
  return { capacity: header.inputs.guests.max, group: 1 };
}

function simulate({ capacity, group }, guests) {
  if (!Number.isInteger(guests) || guests < 0 || guests > capacity) throw new RangeError("Too many guests.");
  return capacity - Math.floor(guests / group) * group;
}

mkdirSync(scratch, { recursive: true });
const work = mkdtempSync(join(scratch, "class-"));
function save(name, data) {
  const path = join(work, name);
  writeFileSync(path, data, { flag: "wx" });
  return path;
}

function run(status, [bin, ...args]) {
  // Use local files for the two streams so no IPC sockets are needed.
  const out = join(work, "stdout");
  const err = join(work, "stderr");
  const stdio = ["ignore", openSync(out, "w"), openSync(err, "w")];
  try {
    const result = spawnSync(bin, args, {
      cwd: root, stdio, timeout: 90000,
      env: { PATH: process.env.PATH, HOME: work, TMPDIR: work, RUSTUP_AUTO_INSTALL: "0" },
    });
    if (bin === cli && result.error?.code === "ENOENT") {
      throw new Error("--blasto needs a local release build at .scratch/target/release/blasto.");
    }
    if (result.error) throw result.error;
    const stdout = readFileSync(out, "utf8");
    const stderr = readFileSync(err, "utf8");
    assert.equal(result.status, status, stderr || stdout);
    return { stdout, stderr };
  } finally {
    closeSync(stdio[1]);
    closeSync(stdio[2]);
  }
}

function check(status, ...args) {
  const reference = JSON.parse(run(status, [...node, "spec/check.mjs", ...args]).stdout);
  if (compiled) {
    const native = JSON.parse(run(status, [cli, "spec", "check", ...args]).stdout);
    assert.deepEqual(native, reference);
  }
  return reference;
}

function buildTargets({ capacity, group }) {
  const source = save(`class-${group}.blasto`, `function main(guests: u32): void {
    if (guests > ${capacity}) {
        fail("Too many guests.");
    }
    console.log(${capacity} - (guests / ${group}) * ${group});
}
`);
  const native = join(work, `class-${group}`);
  const wasm = native + ".wasm";
  run(0, [cli, "build", source, "--release", "-o", native]);
  run(0, [cli, "build", source, "--release", "--target", "wasm32-wasip1", "-o", wasm]);
  return [
    ["blasto-native", [native]],
    ["blasto-wasi", [process.execPath, "--no-warnings", "tests/wasi.mjs", wasm]],
  ];
}

function checkBaselineQuestion(base) {
  const review = [...node, "ai/propose.mjs", "ai/room-context.json",
    "--review", "ai/room-review.json", "ai/room-reply.json"];
  const reply = { version: 1, operation: "room.seats.v1", revision: 1, scenario: "full", inputs: { guests: 5 } };
  const drafts = JSON.parse(run(0, review).stdout);
  assert.deepEqual(drafts, [{ ...reply, question: "What should the app show when all five seats are taken?" }]);
  const proposal = save("question.json", JSON.stringify(drafts[0]));
  assert.deepEqual(check(3, base, "--proposal", proposal),
    { state: "review-needed", scenario: "full", changes: [] });

  // Neither a sixth guest nor a suggested answer belongs in the original review.
  for (const [name, change, diagnostic] of [
    ["six", { inputs: { guests: 6 } }, /guests must be a whole number from 0 to 5/],
    ["answer", { expected: 0 }, /Unexpected fields/],
  ]) {
    const mistaken = save(name + ".json", JSON.stringify({ ...reply, scenario: name, ...change }));
    const rejected = run(1, [...review, mistaken]);
    assert.equal(rejected.stdout, "");
    assert.match(rejected.stderr, diagnostic);
  }
}

function checkSavedReport(base, file) {
  const saved = "spec/room-results-v2.json";
  const replay = ["--results", saved, "--target", "python"];
  assert.deepEqual(check(0, base, ...replay), { state: "examples-match", target: "python", examples: 2 });
  assert.deepEqual(check(3, file, "--against", base, "--plan"), { state: "review-needed" });
  assert.deepEqual(check(1, file, ...replay), {
    state: "invalid", message: "Check the file version, operation and revision.",
  });
  // Even relabeling a copy cannot make the five-seat limits current.
  const old = JSON.parse(readFileSync(join(root, saved), "utf8"));
  assert.equal(old.revision, 1);
  assert.deepEqual(old.inputs, { guests: { min: 0, max: 5 } });
  assert.deepEqual(old.output, old.inputs.guests);
  const relabeled = save("relabeled.json", JSON.stringify({ ...old, revision: 3 }));
  assert.deepEqual(check(1, file, "--results", relabeled, "--target", "python"), {
    state: "invalid", message: "The reported names, limits, units or missing value policy differ from the spec.",
  });
  console.log("The saved five-seat report matches revision 1 and is stale for trial revision 3, even if relabeled.");
}

function exercise() {
  const base = "spec/room.blastospec";
  checkBaselineQuestion(base);
  // Revision 2 is already a five-seat draft. Keep this trial separate.
  const file = save("trial.json", JSON.stringify({
    version: 1, operation: "room.seats.v1", revision: 3,
    purpose: "Try counting free seats in a six-seat class.",
    inputs: { guests: { min: 0, max: 6 } }, output: { min: 0, max: 6 },
    examples: [
      { id: "start", rule: "All six seats start free.", inputs: { guests: 0 }, expected: 6 },
      { id: "two", rule: "Two arrivals leave four seats.", inputs: { guests: 2 }, expected: 4 },
    ],
  }));
  checkSavedReport(base, file);

  const { cases, ...header } = check(0, file, "--plan");
  assert.deepEqual(cases, [{ id: "start", inputs: { guests: 0 } }, { id: "two", inputs: { guests: 2 } }]);
  const recipe = { operation: "room.seats.v1", revision: 3, rule: "one-seat-per-guest" };
  const counter = rebuild(header, recipe);
  assert.throws(() => rebuild({ ...header, cases }, recipe));
  assert.throws(() => rebuild(header, { ...recipe, revision: 1 }));
  assert.throws(() => rebuild({ ...header, output: { min: 0, max: 5 } }, recipe));

  // A current report from a counter still using five seats is a mismatch.
  const wrong = cases.map(({ id, inputs }) => ({ id, inputs, actual: 5 - inputs.guests }));
  const report = save("wrong.json", JSON.stringify({ ...header, target: "simulation", results: wrong }));
  assert.deepEqual(check(4, file, "--results", report, "--target", "simulation"),
    { state: "mismatch", target: "simulation", failed: ["start", "two"] });
  console.log("Using five seats in a current report failed both examples.");

  // Independent tally for the hypothesis. Start with six empty seats and
  // cross one off per arrival. These seven checks stay outside the Spec.
  const expected = [6, 5, 4, 3, 2, 1, 0];
  function verify(model, wantedMisses) {
    function compare(target, counts) {
      const results = cases.map(({ id, inputs }) => ({ id, inputs, actual: counts[inputs.guests] }));
      const report = save(`${target}-${model.group}.json`, JSON.stringify({ ...header, target, results }));
      assert.deepEqual(check(0, file, "--results", report, "--target", target),
        { state: "examples-match", target, examples: 2 });
      const misses = expected.flatMap((value, guests) => counts[guests] === value ? [] : [guests]);
      assert.deepEqual(misses, wantedMisses);
      console.log(`[${target}] Both trial examples matched. ` + (misses.length
        ? `Counting pairs failed at ${misses.join(", ")} guests.`
        : `Seats left for 0 through 6 guests were ${counts.join(", ")}.`));
    }

    const counts = expected.map((_, guests) => simulate(model, guests));
    assert.throws(() => simulate(model, 7), RangeError);
    compare("simulation", counts);
    if (!compiled) return;
    for (const [target, command] of buildTargets(model)) {
      const measured = expected.map((_, guests) => {
        const { stdout } = run(0, [...command, String(guests)]);
        assert.match(stdout, /^[0-6]\r?\n$/);
        return Number(stdout);
      });
      const overflow = run(1, [...command, "7"]);
      assert.equal(overflow.stdout, "");
      assert.match(overflow.stderr, /^Too many guests\.\r?\n$/);
      assert.deepEqual(measured, counts);
      compare(target, measured);
    }
  }
  verify(counter, []);
  verify({ ...counter, group: 2 }, [1, 3, 5]);
  console.log("Seven guests were rejected. The trial and the original full-class question still need review.");
}

try {
  exercise();
} finally {
  rmSync(work, { recursive: true, force: true });
}
