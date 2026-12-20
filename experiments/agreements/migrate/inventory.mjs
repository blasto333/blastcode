// Offline scan of a trusted, stationary local checkout. No includes or app entry points.
import { constants, accessSync, lstatSync, mkdirSync, opendirSync, realpathSync, writeFileSync } from "node:fs";
import { basename, dirname, extname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";
import { inspectSource } from "./source.mjs";

const limits = { entries: 4096, files: 128, depth: 16, fileBytes: 256 * 1024,
  totalBytes: 8 * 1024 * 1024, seconds: 60 };
const defaultCli = fileURLToPath(new URL("../../../target/release/blasto", import.meta.url));

function scan(args) {
  const [app, output, flag, binary] = args;
  if (args.length !== 2 && !(args.length === 4 && flag === "--cli")) {
    throw new Error("Usage: node inventory.mjs APP_DIR NEW_OUTPUT_DIR [--cli CLI]");
  }
  const cli = resolve(binary ?? defaultCli);
  accessSync(cli, constants.X_OK);
  if (!lstatSync(realpathSync(cli)).isFile()) throw new Error("Choose the Blasto CLI binary.");
  const input = resolve(app);
  if (!lstatSync(input).isDirectory()) throw new Error("Choose a regular application directory.");
  const root = realpathSync(input);
  const out = join(realpathSync(dirname(output)), basename(output));
  for (const destination of [out, realpathSync(tmpdir())]) {
    const rel = relative(root, destination);
    if (!isAbsolute(rel) && rel !== ".." && !rel.startsWith(".." + sep)) {
      throw new Error("Keep output and temporary directories outside the application.");
    }
  }
  mkdirSync(out, { mode: 0o700 });
  const save = (name, data) => writeFileSync(join(out, name), data, { flag: "wx", mode: 0o600 });
  const deadline = performance.now() + limits.seconds * 1000;
  const files = [];
  const counts = { checked: 0, manual: 0, skipped: 0, excluded: 0 };
  let entries = 0;
  let bytes = 0;
  let stopped = null;

  function visit(dir, depth) {
    const handle = opendirSync(dir);
    try {
      while (!stopped) {
        if (performance.now() >= deadline) { stopped = "seconds"; break; }
        const entry = handle.readSync();
        if (!entry) break;
        if (entries >= limits.entries) { stopped = "entries"; break; }
        entries++;
        const name = entry.name;
        if (name.startsWith(".") || name.includes("\uFFFD") ||
            ["vendor", "node_modules"].includes(name) || entry.isSymbolicLink()) {
          counts.excluded++;
          continue;
        }
        const path = join(dir, name);
        if (entry.isDirectory()) {
          if (depth >= limits.depth) { stopped = "depth"; break; }
          visit(path, depth + 1);
          continue;
        }
        if (extname(name) !== ".php") continue;
        if (files.length >= limits.files) { stopped = "files"; break; }
        const item = { path: relative(root, path).split(sep).join("/") };
        files.push(item);
        const file = lstatSync(path);
        if (!file.isFile() || file.size > limits.fileBytes || bytes + file.size > limits.totalBytes) {
          item.status = "skipped";
          item.reason = !file.isFile() ? "not-regular" : file.size > limits.fileBytes ? "fileBytes" : "totalBytes";
        } else {
          bytes += file.size;
          let imported;
          try {
            imported = inspectSource(cli, path, deadline);
          } catch {
            // Unsupported modules can contain private paths and literals in diagnostics.
          }
          item.functions = imported?.functions ?? [];
          item.status = imported?.source ? "checked" : "manual";
          if (imported?.source) {
            item.output = String(files.length).padStart(3, "0") + ".blasto";
            save(item.output, imported.source);
          }
        }
        counts[item.status]++;
      }
    } finally {
      handle.closeSync();
    }
  }

  visit(root, 0);
  const report = { schema: "blasto.inventory.v1", requires_review: true, limits, stopped,
    entries, bytes, counts, files };
  save("inventory.json", JSON.stringify(report, null, 2) + "\n");
  console.log(JSON.stringify({ counts, stopped }));
  if (stopped) process.exitCode = 3;
}

try {
  scan(process.argv.slice(2));
} catch (error) {
  console.error(error.code ? "Check the input, CLI and unused output directory." : error.message);
  process.exitCode = 1;
}
