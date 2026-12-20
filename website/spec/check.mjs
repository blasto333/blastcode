// Build tests choose the programs, inputs and targets. The drafts are data only.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const checker = fileURLToPath(new URL("../../spec/check.mjs", import.meta.url));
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
  const { purpose, examples, ...declared } = JSON.parse(readFileSync(file, "utf8"));
  assert.deepEqual(declared, header);
  assert.ok(purpose.trim() && results.length > 0);
  const observed = new Map(results.map(row => [row.id, row]));
  assert.equal(observed.size, results.length);
  for (const { id, rule, inputs, expected } of examples) {
    assert.ok(rule.trim());
    assert.deepEqual(observed.get(id), { id, inputs, actual: expected }, name + " / " + id);
    observed.delete(id);
  }
  assert.equal(observed.size, 0, "A measured case is missing from " + name);

  // The site and Spec ship in separate PRs. Always compare above, then use
  // the full checker as well whenever the Spec project is in this checkout.
  if (!existsSync(new URL("../../spec/", import.meta.url))) {
    console.log(name + " matched the site draft. Full Spec checker unavailable in this checkout.");
    return;
  }
  const dir = mkdtempSync(join(tmpdir(), "blasto-site-"));
  try {
    const report = join(dir, "report.json");
    writeFileSync(report, JSON.stringify({ ...header, target, results }), { flag: "wx" });
    const checked = execFileSync(process.execPath, [checker, file, "--results", report, "--target", target],
      { encoding: "utf8" });
    assert.deepEqual(JSON.parse(checked), { state: "examples-match", target, examples: results.length });
    console.log("Blasto Spec checked " + results.length + " " + name + " examples on " + target);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
