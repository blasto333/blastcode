// The test chooses the programs, inputs and targets. The specs supply only decisions.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const compiler = join(root, "target/release", process.platform === "win32" ? "blasto.exe" : "blasto");
export const growthReports = {};
const cwd = mkdtempSync(join(tmpdir(), "blasto-growth-"));
const options = { cwd, encoding: "utf8" };
const blasto = (...args) => execFileSync(compiler, args, options);
const flag = unit => ({ min: 0, max: 1, unit });

function check(target, run) {
  function observe(rule, first, second) {
    const output = run([rule, String(first), String(second)]);
    assert.match(output, /^[01]\n$/);
    return Number(output);
  }
  const reserve = {
    operation: "website.steakhouse.reserve.v1",
    inputs: { has_link: flag("link_present"), verified: flag("link_verified") },
    output: flag("show_reserve"),
    results: [["missing", 0, 0], ["removed", 0, 1], ["unchecked", 1, 0], ["ready", 1, 1]]
      .map(([id, has_link, verified]) => ({
        id, inputs: { has_link, verified }, actual: observe("reserve", has_link, verified),
      })),
  };
  const build = {
    operation: "website.steakhouse.test-build.v1",
    inputs: { connected: flag("account_connected"), approved: flag("owner_approved") },
    output: flag("allow_test_build"),
    results: [["suggested", 0, 0], ["disconnected", 0, 1], ["pending", 1, 0], ["approved", 1, 1]]
      .map(([id, connected, approved]) => ({
        id, inputs: { connected, approved }, actual: observe("build", connected, approved),
      })),
  };
  growthReports[target] = {};
  for (const [name, report] of Object.entries({ reserve, build })) {
    const data = JSON.stringify({ version: 2, revision: 1, target, ...report });
    writeFileSync(join(cwd, target + "-" + name + ".json"), data, { flag: "wx" });
    growthReports[target][name] = data;
  }
  const checked = JSON.parse(blasto("spec", "check", join(root, "website/spec/growth-reserve.json"),
    "--results", target + "-reserve.json", "--target", target,
    "--also", join(root, "website/spec/growth-build.json"),
    "--results", target + "-build.json", "--target", target));
  assert.equal(checked.state, "examples-match");
  assert.deepEqual(checked.checks.map(item => item.passed.length), [4, 4]);
}

try {
  copyFileSync(join(root, "website/growth.blasto"), join(cwd, "growth.blasto"));
  writeFileSync(join(cwd, "main.blasto"), `import { showReserve, allowTestBuild } from "./growth.blasto";
function main(rule: string, first: u32, second: u32): void {
    if (rule === "reserve") { console.log(showReserve(first, second)); }
    if (rule === "build") { console.log(allowTestBuild(first, second)); }
}
`, { flag: "wx" });
  const native = join(cwd, process.platform === "win32" ? "growth.exe" : "growth");
  blasto("check", "main.blasto");
  blasto("build", "main.blasto", "-o", native);
  blasto("build", "main.blasto", "--target", "wasm32-wasip1", "-o", "growth.wasm");
  check("blasto-native", args => execFileSync(native, args, options));
  check("blasto-wasi", args => execFileSync(process.execPath,
    ["--no-warnings", join(root, "tests/wasi.mjs"), "growth.wasm", ...args], options));
  console.log("Blasto Spec checked 8 growth examples on native and WASI.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
