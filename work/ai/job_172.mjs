// Offline synthetic example. Run node ai/job_172.mjs for the reference check.
// Pass a trusted local Blasto executable to also run replay and fix on the copy.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// This fixture shows the last two characters only when at least one stays
// covered. Count Unicode scalars, as Blasto does for chars() and slice().
const visible = [["Q", "*"], ["TEA", "*EA"], ["MINT", "**NT"]];
const hidden = [["", ""], ["🍵", "*"], ["ZK", "**"], ["A🍐", "**"], ["PEACH", "***CH"]];
const tests = rows => rows.map(([input, want]) =>
  `test(mask("${input}") === "${want}");\n`).join("");
const source = `function mask(label: string): string {
    const n = label.chars();
    const cut = n > 2 ? n - 2 : 1;
    const stars = "*".repeat(cut);
    const partial = stars + label.slice(cut, n);
    const masked = n > 2 ? partial : "*".repeat(n);
    return stars + label.slice(-2, n);
}

${tests(visible)}
function main(): void {}
`;
const expression = "stars + label.slice(-2, n)";
const expected = source.replace(`return ${expression};`, "return masked;");
assert.notEqual(expected, source);

// Both handwritten replies are tied to the same original bytes. Neither
// contains test data. Never evaluate a reply as JavaScript.
const id = "mask.body";
const rev = "d9415284dc39d075d53061aa0e76d95b25d2f6ca855e2eb3fcba86522dd0b30d";
const mistaken = { id, rev, replace: "partial" };
const useful = { id, rev, replace: "masked" };
assert.equal(createHash("sha256").update(source).digest("hex"), rev);

function observed(label, choice) {
  const chars = Array.from(label);
  const cut = Math.max(1, chars.length - 2);
  const stars = "*".repeat(cut);
  if (choice === expression) return stars + chars.slice(-2).join("");
  if (choice === "masked" && chars.length <= 2) return "*".repeat(chars.length);
  assert.ok(choice === "masked" || choice === "partial");
  return stars + chars.slice(cut).join("");
}

function misses(rows, choice) {
  return rows.filter(([input, want]) => observed(input, choice) !== want).length;
}

const cli = process.argv[2] && resolve(process.argv[2]);
const scratch = fileURLToPath(new URL("../.scratch/", import.meta.url));
mkdirSync(scratch, { recursive: true });
const dir = mkdtempSync(join(scratch, "job-172-"));
const file = name => join(dir, name);
const copy = file("copy.blasto");
const backup = copy + ".bak";
const fixtures = {
  "original.blasto": source,
  "held-out.tests": tests(hidden),
  "mistaken.json": JSON.stringify(mistaken),
  "useful.json": JSON.stringify(useful),
};

function checkFiles(contents, applied) {
  const names = [...Object.keys(fixtures), "copy.blasto"];
  if (applied) names.push("copy.blasto.bak");
  assert.deepEqual(readdirSync(dir).sort(), names.sort());
  for (const [name, bytes] of Object.entries(fixtures)) {
    assert.ok(readFileSync(file(name)).equals(Buffer.from(bytes)), "A protected fixture changed");
  }
  assert.ok(readFileSync(copy).equals(Buffer.from(contents)), "Unexpected change to the copy");
  if (applied) assert.ok(readFileSync(backup).equals(Buffer.from(source)));
}

function run(status, command, ...args) {
  const result = spawnSync(cli, [command, "copy.blasto", "--function", "mask", "--json", ...args], {
    cwd: dir, timeout: 90000, encoding: "utf8",
    env: { PATH: process.env.PATH, TMPDIR: dir, RUSTUP_AUTO_INSTALL: "0" },
  });
  if (result.error) throw result.error;
  const output = result.stdout + result.stderr;
  for (const value of hidden.flat()) {
    if (value && !source.includes(value)) assert.ok(!output.includes(value), "Hidden data in repair output");
  }
  assert.ok(!output.includes("held-out.tests"), "Hidden file name in repair output");
  const report = JSON.parse(result.stdout);
  assert.equal(result.status, status, report.code);
  return report;
}

try {
  for (const [name, text] of Object.entries(fixtures)) {
    writeFileSync(file(name), text, { flag: "wx", mode: 0o600 });
  }
  copyFileSync(file("original.blasto"), copy);
  checkFiles(source, false);

  assert.equal(observed("Q", expression), "*Q");
  assert.equal(misses(visible, expression), 1);
  console.log('For "Q", slice(-2, n) starts at zero. Appending the whole label gives "*Q" instead of "*".');
  const replies = ["mistaken.json", "useful.json"].map(name => JSON.parse(readFileSync(file(name), "utf8")));
  const scores = replies.map(reply => {
    assert.equal(reply.id, id);
    assert.equal(reply.rev, rev);
    return [misses(visible, reply.replace), misses(hidden, reply.replace)];
  });
  assert.deepEqual(scores, [[0, 3], [0, 0]]);
  const passing = replies.filter((_, i) => scores[i].every(count => count === 0));
  assert.deepEqual(passing, [useful]);
  console.log('The "partial" reply passes all 3 visible cases but fails 3 hidden cases. It still reveals the last character of a two-character label.');
  console.log('The "masked" reply covers short labels in full and passes all 8 reference cases.');

  if (cli) {
    const request = run(0, "replay");
    assert.deepEqual([request.id, request.rev, request.expression], [id, rev, expression]);
    assert.deepEqual(request.failure, { line: 10, expr: 'mask("Q")', got: '"*Q"', want: '"*"' });
    checkFiles(source, false);

    const fix = (status, reply, ...flags) => run(status, "fix", "--reply", reply,
      "--hidden-tests", "held-out.tests", ...flags);
    const rejected = fix(1, "mistaken.json", "--apply");
    assert.equal(rejected.ok, false);
    assert.equal(rejected.code, "hidden_regression");
    checkFiles(source, false);

    for (const applied of [false, true]) {
      const report = fix(0, "useful.json", ...(applied ? ["--apply"] : []));
      assert.deepEqual(report, {
        ...useful, expression, ok: true, status: "verified", tests: visible.length,
        hidden_tests: hidden.length, targets: ["native", "wasm32-wasip1"], model_called: false, applied,
      });
      checkFiles(applied ? expected : source, applied);
    }
    console.log("Native and WASI agreed. The mistaken edit was blocked. The backup matches the original.");
  } else {
    // Reference demonstration only. No compiler result is inferred from this edit.
    writeFileSync(copy, readFileSync(copy, "utf8").replace(expression, passing[0].replace));
    checkFiles(expected, false);
    console.log("Blasto replay, native and WASI checks skipped. Supply a local CLI to run them.");
  }
  console.log(`Copy only · ${expression} → ${passing[0].replace}`);
  console.log("The original, visible tests, hidden cases and saved replies stayed intact.");
} finally {
  rmSync(dir, { recursive: true, force: true });
}
