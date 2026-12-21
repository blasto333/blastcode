// Build tests choose the programs, inputs and targets. The drafts are data only.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

export const checker = fileURLToPath(new URL(
  process.platform === "win32" ? "../../target/release/blasto.exe" : "../../target/release/blasto",
  import.meta.url));
const interfaces = {
  cart: {
    operation: "website.cart.total.v1", target: "blasto-browser",
    inputs: {
      price: { min: 0, max: 65535, unit: "dollars" },
      quantity: { min: 0, max: 65535, unit: "items" },
    },
    output: { min: 0, max: 4294967295, unit: "dollars" },
  },
  greeting: {
    operation: "website.greeting.status.v1", target: "blasto-worker",
    inputs: { request: { min: 1, max: 4, unit: "request_id" } },
    output: { min: 100, max: 599, unit: "http_status" },
  },
};

export function checkSiteSpec(name, results) {
  assert.ok(Object.hasOwn(interfaces, name));
  const file = fileURLToPath(new URL(name + ".json", import.meta.url));
  const { target, ...signature } = interfaces[name];
  const header = { version: 2, revision: 1, ...signature };
  const dir = mkdtempSync(join(tmpdir(), "blasto-site-"));
  try {
    const report = join(dir, "report.json");
    const data = JSON.stringify({ ...header, target, results }, null, 2) + "\n";
    writeFileSync(report, data, { flag: "wx", mode: 0o600 });
    const checked = execFileSync(checker, ["spec", "check", file, "--results", report, "--target", target],
      { encoding: "utf8" });
    assert.deepEqual(JSON.parse(checked), { state: "examples-match", target, examples: results.length });
    console.log("Blasto Spec checked " + results.length + " " + name + " examples on " + target);
    return data;
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
