import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

assert.equal(process.argv.length, 3, "usage: node tests/inventory.mjs CLI");
const cli = resolve(process.argv[2]);
const script = fileURLToPath(new URL("../inventory.mjs", import.meta.url));
const total = readFileSync(new URL("../examples/total.php", import.meta.url), "utf8");
const cwd = mkdtempSync(join(tmpdir(), "app-inventory-"));
const root = join(cwd, "private-app");
const out = join(cwd, "review");

function scan(path, status) {
  const result = spawnSync(process.execPath, [script, root, path, "--cli", cli],
    { encoding: "utf8", timeout: 30_000 });
  assert.equal(result.status, status, result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /private-app|secret|\.php|total\(/);
}

try {
  mkdirSync(root);
  for (const name of ["nested", ".hidden", "vendor", "node_modules"]) {
    mkdirSync(join(root, name));
    writeFileSync(join(root, name, "total.php"), total);
  }
  writeFileSync(join(root, "total.php"), total);
  writeFileSync(join(root, "manual.php"), total + "\nfunction blocked(): int { return rand(); }");
  writeFileSync(join(root, "secret.php"), "<?php echo 'secret-value';");
  writeFileSync(join(root, "large.php"), Buffer.alloc(262145));
  writeFileSync(join(root, "note.txt"), "secret");
  if (process.platform !== "win32") {
    symlinkSync(join(root, "total.php"), join(root, "link.php"));
    symlinkSync(root, join(root, "loop"));
    symlinkSync(root, join(cwd, "alias"));
    scan(join(cwd, "alias", "review"), 1);
  }
  scan(join(root, "review"), 1);
  assert.equal(existsSync(join(root, "review")), false);
  scan(out, 0);
  scan(out, 1);
  const raw = readFileSync(join(out, "inventory.json"), "utf8");
  assert.ok(!raw.includes(root) && !raw.includes("secret-value"));
  const { files, stopped, counts } = JSON.parse(raw);
  assert.equal(stopped, null);
  assert.deepEqual(counts, { checked: 2, manual: 2, skipped: 1, excluded: process.platform === "win32" ? 3 : 5 });
  const generated = files.filter(f => f.status === "checked");
  assert.equal(new Set(generated.map(f => f.output)).size, 2);
  for (const entry of generated) {
    const path = join(out, entry.output);
    assert.match(readFileSync(path, "utf8"), /function total\(/);
    if (process.platform !== "win32") assert.equal(statSync(path).mode & 0o077, 0);
  }
  const manual = files.find(f => f.path === "manual.php");
  assert.deepEqual(manual.functions.map(f => f.status), ["candidate", "blocked"]);
  assert.equal(manual.output, undefined);
  assert.equal(files.find(f => f.path === "large.php").reason, "fileBytes");
  assert.equal(readFileSync(join(root, "total.php"), "utf8"), total);
  console.log("Source inventory, compiler checks, skipped inputs and private outputs passed.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
