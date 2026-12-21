// Test tooling only. The two reports come from the fixed local test programs.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { closeSync, mkdirSync, mkdtempSync, openSync, realpathSync, rmdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { checker } from "./check.mjs";

const specs = fileURLToPath(new URL(".", import.meta.url));
const root = realpathSync(join(specs, "../.."));

function saveFolder(path) {
  const dest = resolve(path);
  const parent = realpathSync(dirname(dest));
  const fromRoot = relative(root, parent);
  if (fromRoot !== ".." && !fromRoot.startsWith(".." + sep) && !isAbsolute(fromRoot)) {
    throw new Error("Choose a new folder outside the checkout.");
  }
  const folder = join(parent, basename(dest));
  mkdirSync(folder, { mode: 0o700 });
  return folder;
}

export function replay(cart, greeting, output) {
  const reports = [["cart-results.json", cart], ["greeting-results.json", greeting]];

  const dir = mkdtempSync(join(tmpdir(), "blasto-feature-"));
  try {
    for (const [name, data] of reports) writeFileSync(join(dir, name), data, { flag: "wx", mode: 0o600 });
    const result = JSON.parse(execFileSync(checker, ["spec", "check", join(specs, "cart.json"),
      "--results", join(dir, "cart-results.json"), "--target", "blasto-browser",
      "--also", join(specs, "greeting.json"),
      "--results", join(dir, "greeting-results.json"), "--target", "blasto-worker",
    ], { encoding: "utf8" }));
    assert.equal(result.state, "examples-match");
    assert.deepEqual(result.checks.map(check => check.passed.length), [4, 4]);
    if (output !== undefined) {
      const folder = saveFolder(output);
      const created = [];
      try {
        for (const [name, data] of reports) {
          const path = join(folder, name);
          const fd = openSync(path, "wx", 0o600);
          created.push(path);
          try {
            writeFileSync(fd, data);
          } finally {
            closeSync(fd);
          }
        }
      } catch (error) {
        for (const path of created) rmSync(path, { force: true });
        rmdirSync(folder);
        throw error;
      }
    }
    return result;
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
