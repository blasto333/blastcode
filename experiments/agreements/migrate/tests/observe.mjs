import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync, mkdtempSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { infer } from "../infer.mjs";

const cli = fileURLToPath(new URL("../observe.mjs", import.meta.url));
const cwd = mkdtempSync(join(tmpdir(), "observe-"));
const sample = ["", "", "5,3", "15", "Cart screen", "n", ""];
const saved = folder => join(cwd, folder, "observations.json");
const read = folder => JSON.parse(readFileSync(saved(folder), "utf8"));
const evidence = ["--evidence", "evidence.json"];

function run(folder, lines, extra = [], status = 0) {
  const result = spawnSync(process.execPath, [cli, folder, ...extra], {
    cwd, input: lines.join("\n") + "\n", encoding: "utf8", timeout: 5000,
  });
  if (result.error) throw result.error;
  assert.equal(result.status, status, result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /DO_NOT_COPY/);
  if (status && folder === "bad") assert.equal(existsSync(saved(folder)), false);
  return result.stderr;
}

try {
  run("cart", [...sample.slice(0, 5), "yes", "2,4", "8", "Checkout", "n", "Does tax count?", ""]);
  const cart = read("cart");
  assert.deepEqual(cart, {
    name: "total", inputs: ["price", "quantity"],
    cases: [
      { values: [5, 3], expected: 15, evidence: "Cart screen" },
      { values: [2, 4], expected: 8, evidence: "Checkout" },
    ],
    questions: ["Does tax count?"],
  });
  assert.deepEqual(infer(cart).candidates, ["price * quantity"]);
  run("cart", sample, [], 1);
  assert.deepEqual(read("cart"), cart);
  if (process.platform !== "win32") assert.equal(statSync(saved("cart")).mode & 0o077, 0);

  run("custom", ["points", "one, two, three, four", "0,1,2,4294967295", "4294967295", "Score", "", ""]);
  assert.deepEqual(read("custom").cases[0].values, [0, 1, 2, 4294967295]);
  const conflict = run("repeat", [...sample.slice(0, 5), "y", "5,3", "14", "Cart", "n", ""]);
  assert.match(conflict, /Different results/);
  assert.equal(read("repeat").cases.length, 2);
  assert.throws(() => infer(read("repeat")), /conflicting answers/);

  writeFileSync(join(cwd, "evidence.json"), JSON.stringify({
    schema: "blasto.evidence.v1",
    frames: [{ time_ms: 0 }, { time_ms: 3000, file: "../../DO_NOT_COPY", words: [{ text: "DO_NOT_COPY" }] }],
  }));
  const frameCase = ["double", "number", "9", "18", "Offer", "2", "n", ""];
  const prompts = run("frames", frameCase, evidence);
  assert.match(prompts, /Frame 2 at 3000 ms/);
  assert.deepEqual(read("frames"), {
    name: "double", inputs: ["number"], cases: [{ values: [9], expected: 18, evidence: "Offer (frame 2)" }],
    questions: [],
  });

  for (const [i, invalid] of [
    [0, "main"], [0, "constructor"], [0, "order()"], [1, "x,x"], [1, "a,b,c,d,e"], [1, "price,u32"],
    [2, "5"], [2, "1,-1"], [2, "0,3.14"], [2, "3,2e4"], [3, "4294967296"], [3, "15 USD"],
    [4, "<script>"], [5, "maybe"], [6, "\u001b[2J"],
  ]) run("bad", sample.with(i, invalid), [], 1);
  run("bad", sample.slice(0, 4), [], 1);
  run("bad", ["x".repeat(16385)], [], 1);
  run("bad", sample, ["--url", "DO_NOT_COPY"], 1);
  for (const value of ["0", "3"]) run("bad", frameCase.with(5, value), evidence, 1);
  const screen = (id, price, qty, total) => ({
    file: "frame-0" + id + ".png", time_ms: (id - 1) * 5000, width: 560, height: 360, ocr: "ok",
    words: [["Price", price], ["Quantity", qty], ["Total", total]].flatMap(([label, value], index) => [
      { text: label, x: 40, y: 40 + index * 100, width: 100, height: 32 },
      { text: String(value), x: 160, y: 40 + index * 100, width: 28, height: 32 },
    ]),
  });
  writeFileSync(join(cwd, "evidence.json"), JSON.stringify({
    schema: "blasto.evidence.v1", review_required: true,
    frames: [screen(1, 5, 3, 15), screen(2, 2, 4, 8), screen(3, 6, 3, 99)],
  }));
  const suggestion = run("suggest", ["", "", "yes", "y", "", "n", ""], evidence);
  assert.match(suggestion, /Frame 1 suggests price=5, quantity=3 → 15/);
  assert.deepEqual(read("suggest").cases.map(row => row.evidence), ["Frame 1", "Frame 2"]);
  assert.deepEqual(infer(read("suggest")).candidates, ["price * quantity"]);
  run("bad", ["", "", "y"], evidence, 1);
  run("bad", ["", "", "yes please"], evidence, 1);
  if (process.platform !== "win32") {
    symlinkSync("evidence.json", join(cwd, "link.json"));
    run("bad", frameCase, ["--evidence", "link.json"], 1);
    symlinkSync("cart", join(cwd, "folder"));
    run("folder", sample, [], 1);
  }
  for (const invalid of ["DO_NOT_COPY", '{"frames":[]}', '{"frames":[{"time_ms":"DO_NOT_COPY"}]}',
    JSON.stringify({ frames: Array(13).fill({}) }), " ".repeat(1024 * 1024 + 1)]) {
    writeFileSync(join(cwd, "evidence.json"), invalid);
    run("bad", frameCase, evidence, 1);
  }
  console.log("Observation capture, frame references, input limits and unchanged files passed.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
