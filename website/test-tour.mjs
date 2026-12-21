// The test selects the program and inputs. The spec supplies the expected counts.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { copyFileSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { checker as compiler } from "./spec/check.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
export const tourReports = {};
const cwd = mkdtempSync(join(tmpdir(), "blasto-tour-"));
const options = { cwd, encoding: "utf8" };
const blasto = (...args) => execFileSync(compiler, args, options);

function measure(target, run) {
  const cases = [["one-guide", 3, 1], ["two-guides", 4, 2], ["guests-only", 2, 0]];
  const results = cases.map(([id, guests, staff]) => {
    const output = run([String(guests), String(staff)]);
    assert.match(output, /^[0-9]+\n$/);
    return { id, inputs: { guests, staff }, actual: Number(output) };
  });
  const report = {
    version: 2, operation: "website.tour.seats.v1", revision: 1, target,
    inputs: { guests: { min: 0, max: 4, unit: "guests" }, staff: { min: 0, max: 2, unit: "guides" } },
    output: { min: 0, max: 6, unit: "seats" },
    results,
  };
  const data = JSON.stringify(report);
  writeFileSync(join(cwd, target + ".json"), data, { flag: "wx" });
  tourReports[target] = data;
}

try {
  // Counting only guests must fail both examples with guides.
  const original = spawnSync(compiler, ["test", join(root, "examples/repair/seats.blasto"),
    "--extra-tests", join(root, "examples/repair/seats.tests"), "--json"], options);
  assert.equal(original.status, 1, original.stderr);
  const { tests, failures } = JSON.parse(original.stdout);
  assert.equal(tests, 3);
  assert.deepEqual(failures.map(({ expr, got, want }) => [expr, got, want]),
    [["seats(3, 1)", "3", "4"], ["seats(4, 2)", "4", "6"]]);

  copyFileSync(join(root, "website/tour.blasto"), join(cwd, "tour.blasto"));
  writeFileSync(join(cwd, "main.blasto"), `import { seats } from "./tour.blasto";
function main(guests: u32, staff: u32): void {
    console.log(seats(guests, staff));
}
`, { flag: "wx" });
  const native = join(cwd, process.platform === "win32" ? "tour.exe" : "tour");
  blasto("check", "main.blasto");
  blasto("build", "main.blasto", "-o", native);
  blasto("build", "main.blasto", "--target", "wasm32-wasip1", "-o", "tour.wasm");
  measure("blasto-native", args => execFileSync(native, args, options));
  measure("blasto-wasi", args => execFileSync(process.execPath,
    ["--no-warnings", join(root, "tests/wasi.mjs"), "tour.wasm", ...args], options));
  const checked = blasto("spec", "check", join(root, "website/spec/tour.json"),
    "--compare", "blasto-native", "blasto-native.json", "blasto-wasi", "blasto-wasi.json");
  assert.deepEqual(JSON.parse(checked), {
    state: "examples-match", examples: 3, sourceTarget: "blasto-native", candidateTarget: "blasto-wasi",
  });
  console.log("Blasto Spec checked 3 tour examples on native and WASI.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
