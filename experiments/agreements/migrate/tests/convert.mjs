import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const cli = resolve(process.argv[2] ?? "target/release/blasto");
const here = path => fileURLToPath(new URL("../" + path, import.meta.url));
const sample = JSON.parse(readFileSync(here("examples/total.json"), "utf8"));
const temp = mkdtempSync(join(tmpdir(), "blasto migration-"));
const source = ["--source", here("examples/total.php")];
const saved = join(temp, "observed.json");
const read = path => readFileSync(join(temp, path), "utf8");
function convert(name, observed, extra, status = 0) {
  const args = [here("convert.mjs"), name, "--cli", cli];
  if (observed !== undefined) {
    writeFileSync(saved, typeof observed === "string" ? observed : JSON.stringify(observed));
    args.push("--observed", saved);
  }
  const result = spawnSync(process.execPath, [...args, ...extra], {
    cwd: temp, encoding: "utf8", timeout: 180000,
  });
  assert.equal(result.status, status, result.error?.message ?? result.stderr);
  assert.ok(!result.stdout.includes("Cart screen"), "Unnecessary data in logs");
  if (status !== 0) assert.ok(!existsSync(join(temp, name, "preview")));
  if (existsSync(join(temp, name, "review.json"))) return JSON.parse(read(name + "/review.json"));
}

try {
  const raw = convert("raw", undefined, source, 3);
  assert.equal(raw.state, "source-only");
  assert.ok(read("raw/app.blasto").includes("price: i64"));
  const unclear = { ...sample, cases: [{ values: [2, 2], expected: 4, evidence: "Cart screen" }] };
  const more = convert("more", unclear, ["--verify"], 3);
  assert.equal(more.state, "needs-evidence");
  assert.deepEqual(more.search.next.values, [1, 1]);
  assert.ok(!existsSync(join(temp, "more/app.blasto")));
  assert.equal(convert("one", unclear, [...source, "--verify"], 3).state, "untested-draft");
  const pending = { ...sample, questions: ["Does this include tax?"] };
  assert.equal(convert("open", pending, ["--verify"], 3).questions[0], pending.questions[0]);
  assert.equal(convert("known", pending, [...source, "--verify"], 3).state, "untested-draft");
  convert("invalid", null, [], 1);
  const rawJson = JSON.stringify(sample);
  convert("rounded", rawJson.replace("[5,3]", "[5.0000000000000001,3]"), [], 1);
  convert("duplicate", rawJson.replace('"expected":15', '"expec\\u0074ed":14,"expected":15'), [], 1);
  convert("erased", rawJson.replace('"questions":[]', '"questions":["Tax?"],"questions":[]'), [], 1);
  convert("malformed", { ...sample, name: "cli() {}" }, [], 1);
  convert("mismatch", { ...sample, inputs: ["quantity", "price"] }, source, 1);
  const wrong = structuredClone(sample);
  wrong.cases[0].expected = 14;
  const disagreement = convert("wrong", wrong, [...source, "--verify"], 1);
  assert.equal(disagreement.state, "verification-failed");
  assert.ok(read("wrong/app.blasto").includes("=== 14"));
  for (const [name, options] of [["seen", []], ["both", source]]) {
    const report = convert(name, sample, [...options, "--verify"]);
    assert.equal(report.state, "observations-matched");
    assert.equal(report.requires_review, true);
    const path = join(temp, name, "preview");
    const code = read(name + "/app.blasto");
    assert.ok(!code.includes("Cart screen"));
    assert.equal(code.includes("price: i64"), name === "both");
    assert.ok(read(name + "/preview/public/index.html").includes("<span>quantity</span>"));
    assert.equal(execFileSync(join(path, "app"), ["7", "4"], { encoding: "utf8" }), "28\n");
    assert.ok(spawnSync(join(path, "app"), ["4294967295", "2"]).status > 0);
    assert.ok(!existsSync(join(path, "public/observations.json")));
    assert.ok(!existsSync(join(path, "public/app.blasto")));
  }
  assert.equal(convert("raw", sample, [], 1).state, "source-only");
  console.log("Migration passed. Missing evidence, contradictions, tested drafts, a new input and overflow checked.");
} finally {
  rmSync(temp, { recursive: true, force: true });
}
