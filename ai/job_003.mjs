// Run from the checkout with node ai/job_003.mjs.
// On Node 20 use node --harmony-json-parse-with-source ai/job_003.mjs.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { closeSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { read, validateContext } from "./context.mjs";
import { review } from "./questions.mjs";

const file = name => fileURLToPath(new URL(name, import.meta.url));
const flags = process.execArgv.filter(arg => arg === "--harmony-json-parse-with-source");
const dir = mkdtempSync(file("../.scratch/job-003-"));
const path = join(dir, "context.json");
const limit = 512;
const output = join(dir, "prompt.txt");

try {
  console.log("UTF-8 bytes including LF | revision | current | candidate");
  for (const [name, prefix] of [["class", "room-"], ["shop", ""], ["catalog", "catalog-"]]) {
    const sample = read(file(prefix + "context.json"));
    const saved = read(file(prefix + "reply.json"));
    const owner = read(file(prefix + "review.json"));
    for (const revision of [1, 10000, 4294967295]) {
      const context = { ...sample, revision };
      validateContext(context);
      writeFileSync(path, JSON.stringify(context));
      const fd = openSync(output, "w");
      try {
        execFileSync(process.execPath, [...flags, file("propose.mjs"), path],
          { env: {}, timeout: 5000, stdio: ["ignore", fd, "inherit"] });
      } finally {
        closeSync(fd);
      }
      const raw = readFileSync(output);
      const current = new TextDecoder("utf-8", { fatal: true }).decode(raw);
      assert.ok(current.endsWith("\n"));
      assert.deepEqual(JSON.parse(current.split("\n").at(-2)), context);
      assert.ok(current.includes("version, operation, revision, scenario and inputs."));

      // Only shorten the instruction before the unchanged scenario pattern.
      const candidate = current.replace("Use a short scenario ID matching", "Scenario ID must match");
      assert.notEqual(candidate, current);
      const bytes = Buffer.byteLength(candidate);
      console.log(name, revision, raw.length, raw.length > limit ? "OVER" : "OK", bytes,
        bytes > limit ? "OVER" : "OK");
      if (bytes > limit) process.exitCode = 1;

      // Synthetic revisions only. Keep coverage and deferrals out of the prompt.
      const local = { ...owner, revision };
      const reply = { ...saved, revision };
      const selected = review(context, local, [reply]);
      if (name === "catalog") assert.deepEqual(selected, []); // Already covered.
      else {
        assert.equal(selected.length, 1);
        const { question, ...fields } = selected[0];
        assert.ok(question);
        assert.deepEqual(fields, reply);
      }
      const stale = { ...reply, revision: revision === 1 ? 2 : 1 };
      assert.throws(() => review(context, local, [reply, stale]), /revision/);
      assert.throws(() => review(context, local, [{ ...reply, answer: 0 }]), /Unexpected fields/);
    }
  }
} finally {
  rmSync(dir, { recursive: true, force: true });
}
