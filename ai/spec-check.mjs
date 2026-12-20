import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { requireThat } from "./context.mjs";

export const specLimit = 64 * 1024;

// Spec owns validation. Give its trusted checker private snapshots of the
// exact objects used here. Never reread the owner's paths during validation.
export function checkSnapshots(base, { candidate, report, target }) {
  const dir = mkdtempSync(join(tmpdir(), "blasto-review-"));
  try {
    const checker = fileURLToPath(new URL("../spec/check.mjs", import.meta.url));
    const change = candidate !== undefined;
    const args = change ? ["candidate", "--against", "base", "--plan"]
      : ["base", "--results", "report", "--target", target];
    const second = change ? ["candidate", candidate] : ["report", report];
    for (const [name, value] of [["base", base], second]) {
      writeFileSync(join(dir, name), JSON.stringify(value), { flag: "wx", mode: 0o600 });
    }
    const check = spawnSync(process.execPath, [checker, ...args], {
      cwd: dir, timeout: 5000, encoding: "utf8", env: {},
    });
    const error = "Use a checkout with spec/check.mjs and check the files against the trusted baseline.";
    const states = change ? { 3: "review-needed" } : { 0: "examples-match", 4: "mismatch" };
    requireThat(Object.hasOwn(states, check.status), error);
    const result = JSON.parse(check.stdout);
    requireThat(result.state === states[check.status] && (change || result.target === target), error);
    return result;
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
