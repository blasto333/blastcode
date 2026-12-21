// Only the fixed test entry and the reviewed helper run. The draft is data.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const compiler = join(root, "target/release", process.platform === "win32" ? "blasto.exe" : "blasto");
export const tableReports = {};
const cwd = mkdtempSync(join(tmpdir(), "blasto-steakhouse-"));
const options = { cwd, encoding: "utf8" };
const blasto = (...args) => execFileSync(compiler, args, options);

function measure(target, run) {
  const results = [["none", 0], ["one", 1], ["two", 2]].map(([id, requests]) => {
    const output = run(String(requests));
    assert.match(output, /^[01]\n$/);
    return { id, inputs: { requests }, actual: Number(output) };
  });
  const report = {
    version: 2, operation: "website.steakhouse.confirmations.v1", revision: 1, target,
    inputs: { requests: { min: 0, max: 2, unit: "requests" } },
    output: { min: 0, max: 1, unit: "confirmations" },
    results,
  };
  const data = JSON.stringify(report);
  writeFileSync(join(cwd, target + ".json"), data, { flag: "wx" });
  tableReports[target] = data;
}

try {
  copyFileSync(join(root, "website/steakhouse.blasto"), join(cwd, "steakhouse.blasto"));
  writeFileSync(join(cwd, "main.blasto"), `import { confirmations } from "./steakhouse.blasto";
function main(requests: u32): void {
    console.log(confirmations(requests));
}
`, { flag: "wx" });
  const native = join(cwd, process.platform === "win32" ? "count.exe" : "count");
  blasto("check", "main.blasto");
  blasto("build", "main.blasto", "-o", native);
  blasto("build", "main.blasto", "--target", "wasm32-wasip1", "-o", "count.wasm");
  measure("blasto-native", input => execFileSync(native, [input], options));
  measure("blasto-wasi", input => execFileSync(process.execPath,
    ["--no-warnings", join(root, "tests/wasi.mjs"), "count.wasm", input], options));
  const checked = blasto("spec", "check", join(root, "website/spec/steakhouse.json"),
    "--compare", "blasto-native", "blasto-native.json", "blasto-wasi", "blasto-wasi.json");
  assert.deepEqual(JSON.parse(checked), {
    state: "examples-match", examples: 3, sourceTarget: "blasto-native", candidateTarget: "blasto-wasi",
  });
  console.log("Blasto Spec checked 3 steakhouse examples on native and WASI.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
