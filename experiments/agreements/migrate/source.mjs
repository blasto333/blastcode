// Translate local source with Blasto's checked Tree-sitter importer. The CLI
// path comes from the operator. Never let an input file choose a command.
import { spawnSync } from "node:child_process";
import {
  closeSync, constants, fstatSync, lstatSync, mkdtempSync, openSync,
  readSync, rmSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { extname, join, resolve } from "node:path";

const limit = 256 * 1024; // blasto import php

// Check the open handle too, then give the compiler the bytes we inspected.
// This avoids reopening a path that could now point at a pipe or another file.
function snapshot(path) {
  if (extname(path) !== ".php") throw new Error("Choose a local .php file with typed functions.");
  const entry = lstatSync(path);
  if (!entry.isFile()) throw new Error("Choose a regular .php file without a symlink.");
  const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  try {
    const file = fstatSync(fd);
    if (!file.isFile() || file.dev !== entry.dev || file.ino !== entry.ino) {
      throw new Error("The PHP file changed while opening it. Check the path and try again.");
    }
    const bytes = Buffer.alloc(limit + 1);
    let count = 0;
    while (count < bytes.length) {
      const n = readSync(fd, bytes, count, bytes.length - count, null);
      if (!n) break;
      count += n;
    }
    if (count > limit) throw new Error("Split the PHP file into parts no larger than 256 KiB.");
    return bytes.subarray(0, count);
  } finally {
    closeSync(fd);
  }
}

function request(cli, cwd, list, deadline) {
  const args = ["import", "php", "input.php", ...(list ? ["--list"] : []), "--json"];
  const timeout = Math.min(30_000, Math.ceil(deadline - performance.now()));
  if (timeout <= 0) throw new Error("Import deadline reached.");
  const result = spawnSync(resolve(cli), args, {
    cwd, encoding: "utf8", timeout, killSignal: "SIGKILL", maxBuffer: 4 * 1024 * 1024,
  });
  if (result.error) throw new Error("Could not run Blasto. Check the CLI path. " + result.error.message);
  let report;
  try {
    report = JSON.parse(result.stdout);
  } catch {
    throw new Error("Expected JSON from blasto import php. Check your compiler with blasto doctor.");
  }
  if (result.status !== 0 || report?.ok !== true) {
    const reason = typeof report?.message === "string" ? report.message : "Check the file and CLI version.";
    throw new Error("PHP import stopped. " + reason);
  }
  if (list && report.language === "php" && report.schema === "blasto.import.list.v1" &&
      Array.isArray(report.functions)) {
    return report.functions.map(({ name, line, status }) => ({ name, line, status }));
  }
  if (!list && report.schema === "blasto.import.v1" && report.language === "php" &&
      typeof report.source === "string" && report.source.trim()) return report.source;
  throw new Error("Expected checked PHP importer output. Use a CLI with blasto.import.v1 support.");
}

function withSnapshot(inputPath, action) {
  const bytes = snapshot(inputPath);
  const cwd = mkdtempSync(join(tmpdir(), "blasto-source-"));
  try {
    writeFileSync(join(cwd, "input.php"), bytes, { flag: "wx", mode: 0o600 });
    return action(cwd);
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}

export function importSource(cli, inputPath) {
  return withSnapshot(inputPath, cwd => request(cli, cwd, false, Infinity));
}

export function inspectSource(cli, inputPath, deadline) {
  return withSnapshot(inputPath, cwd => {
    const functions = request(cli, cwd, true, deadline);
    if (functions.some(fn => fn.status !== "candidate")) return { functions };
    try {
      return { functions, source: request(cli, cwd, false, deadline) };
    } catch {
      // A candidate can still fail the compiler. Keep only the inventory.
      return { functions };
    }
  });
}
