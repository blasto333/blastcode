// Keep detailed comparisons local. Only the grouped result can leave this check.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { runCheckers } from "./check-website.mjs";

const draft = fileURLToPath(new URL("./tour-riders.blastospec", import.meta.url));
const runner = fileURLToPath(new URL("./measure.py", import.meta.url));
const targets = ["python", "blasto-native", "blasto-wasi"];

function check(...args) {
  const [native, reference] = runCheckers([draft, ...args]);
  // A single invalid report can have different diagnostic wording.
  if (!args.includes("--also") && [native, reference].every(
    result => result.code === 1 && result.reply.state === "invalid")) return native;
  assert.deepEqual(native, reference);
  return native;
}

function measure() {
  const { code, reply } = check("--plan");
  assert.equal(code, 0);
  assert.equal(reply.operation, "tour.riders.seats.v1");
  assert.equal(reply.revision, 1);
  assert.equal(reply.version, 2);
  assert.equal(reply.cases.length, 3);
  const python = spawnSync("python3", ["-I", runner], {
    input: JSON.stringify(reply), encoding: "utf8", timeout: 5000,
  });
  assert.equal(python.status, 0);
  return python.stdout;
}

// The caller supplies JSON text from the two independent website measurements.
// Keep the bytes intact so duplicate keys and ambiguous numbers stay invalid.
export function checkRiders(nativeText, wasiText) {
  const dir = mkdtempSync(join(tmpdir(), "blasto-riders-"));
  try {
    const files = [measure(), nativeText, wasiText].map((text, i) => {
      // An empty file fails only this target. Never truncate a report into valid JSON.
      const data = typeof text === "string" && Buffer.byteLength(text) <= 65536 ? text : "";
      const file = join(dir, targets[i] + ".json");
      writeFileSync(file, data, { flag: "wx", mode: 0o600 });
      return file;
    });
    const rules = targets.map((target, i) => ["--results", files[i], "--target", target]);
    const { code, reply: summary } = check(...rules.flatMap((args, i) => i ? ["--also", draft, ...args] : args));
    assert.equal(summary.version, 1);
    assert.equal(summary.checks.length, targets.length);
    const [python] = summary.checks;
    for (const [i, args] of rules.entries()) {
      const item = summary.checks[i];
      const single = check(...args);
      assert.equal(item.target, targets[i]);
      assert.equal(item.report, single.reply.state);
      assert.deepEqual(item.failed, single.reply.failed ?? []);
      if (single.code === 0) assert.equal(item.passed.length, single.reply.examples);
      if (i === 0) continue;

      // Both programs must satisfy the draft, even if they share the same mistake.
      const pair = check("--compare", "python", files[0], targets[i], files[i]);
      const failed = [...new Set([...python.failed, ...item.failed])].sort();
      const invalid = python.report === "invalid" || item.report === "invalid";
      assert.equal(pair.code, invalid ? 1 : failed.length ? 4 : 0);
      if (!invalid) assert.deepEqual(pair.reply.mismatches?.map(row => row.id) ?? [], failed);
    }
    return { code, summary };
  } catch {
    throw new Error("Could not verify the rider reports. Check Python and both local checkers.");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
