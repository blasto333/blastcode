// Compile each reviewed agreement against the same case. No model or network.
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const wasi = fileURLToPath(new URL("../../../tests/wasi.mjs", import.meta.url));
const usage = "compare.mjs CLI IMPORTER OLD NEW CASE [--sweep ID FIELD MAX] [--fail-on-expansion]";
const verdicts = new Set(["allowed", "needs_approval", "rejected"]);

function requireValid(ok) {
  if (!ok) throw new Error("Invalid comparison data");
}

// Keep private inputs, generated source and compiler output out of logs.
function run(cwd, executable, args) {
  const child = spawnSync(executable, args, {
    cwd, encoding: "utf8", timeout: 60000, maxBuffer: 4 * 1024 * 1024,
  });
  requireValid(!child.error && child.status === 0);
  return child.stdout;
}

function both(cwd, cli, importer, policy, fixture, flags, name) {
  const source = run(cwd, importer, [policy, fixture, ...flags]);
  const file = name + ".blasto";
  writeFileSync(join(cwd, file), source);
  const binary = join(cwd, name + (process.platform === "win32" ? ".exe" : ""));
  const wasm = name + ".wasm";
  run(cwd, cli, ["build", file, "--release", "-o", binary]);
  run(cwd, cli, ["build", file, "--release", "--target", "wasm32-wasip1", "-o", wasm]);
  const native = run(cwd, binary, []);
  const portable = run(cwd, process.execPath, ["--no-warnings", wasi, wasm]);
  requireValid(native === portable && native.endsWith("\n"));
  return native.slice(0, -1).split("\n");
}

function inspect(lines, ids) {
  requireValid(lines.length === 2);
  // Preserve exact signed 64-bit scores, including integers beyond JS precision.
  const options = JSON.parse(lines[0], (key, value, context) => {
    if (typeof value !== "number") return value;
    const n = BigInt(context.source);
    requireValid(BigInt.asIntN(64, n) === n);
    return JSON.rawJSON(n.toString());
  });
  requireValid(Array.isArray(options) && options.length === ids.length);
  requireValid(JSON.stringify(options) === lines[0]); // Reject duplicate keys too.
  const allowed = new Set();
  const keys = Object.keys(options[0]);
  requireValid(keys.length >= 4 && keys.length <= 16);
  const scores = Array.from({ length: keys.length - 4 }, (_, i) => "score" + i);
  const expected = ["id", "status", "failed", "matched", ...scores];
  for (const [index, row] of options.entries()) {
    const fields = Object.keys(row);
    requireValid(fields.length === expected.length && fields.every((key, i) => key === expected[i]));
    requireValid(row.id === ids[index] && scores.every(key => JSON.isRawJSON(row[key])));
    for (const labels of [row.failed, row.matched]) {
      requireValid(typeof labels === "string" &&
        (!labels || labels.split(",").every(label => /^[A-Za-z_][A-Za-z0-9_]*$/.test(label))));
    }
    const status = row.failed ? "rejected" : row.matched ? "allowed" : "needs_approval";
    requireValid(row.status === status);
    if (row.status === "allowed") allowed.add(row.id);
  }
  const preferred = lines[1] ? lines[1].split(",") : [];
  requireValid(Boolean(preferred.length) === Boolean(allowed.size));
  requireValid(preferred.every((id, i) => allowed.has(id) && (!i || id > preferred[i - 1])));
  return { preferred, statuses: options.map(row => row.status), details: options };
}

export function compare(args) {
  const [compiler, generator, old, next, input, ...flags] = args;
  const guard = flags.at(-1) === "--fail-on-expansion";
  if (guard) flags.pop();
  const [mode, id, field, max] = flags;
  if (!input || (flags.length && (flags.length !== 4 || mode !== "--sweep" ||
      !/^[A-Za-z][A-Za-z0-9_-]{0,63}$/.test(id) || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(field) ||
      !/^(0|[1-9][0-9]{0,4})$/.test(max) || Number(max) > 10000))) {
    throw new Error(usage);
  }
  const cwd = mkdtempSync(join(tmpdir(), "blasto-compare-"));
  try {
    const fixture = join(cwd, "case.json");
    const info = statSync(input);
    requireValid(info.isFile() && info.size <= 1048576);
    const bytes = readFileSync(input);
    writeFileSync(fixture, bytes);
    const evaluate = (source, name) =>
      both(cwd, resolve(compiler), resolve(generator), resolve(source), fixture, flags, name);
    const first = evaluate(old, "original");
    const second = evaluate(next, "proposed");
    const ids = Object.keys(JSON.parse(bytes).options);
    let summary, rows;
    if (mode) {
      requireValid(ids.includes(id) && first.length === Number(max) + 1 && second.length === first.length);
      rows = first.map((before, i) => [before, second[i]]);
      requireValid(rows.every(pair => pair.every(status => verdicts.has(status))));
      summary = { scope: "one option field", id, field, min: 0, max: Number(max) };
    } else {
      const before = inspect(first, ids);
      const after = inspect(second, ids);
      rows = before.statuses.map((status, i) => [status, after.statuses[i]]);
      summary = {
        scope: "supplied options only",
        preferred_before: before.preferred, preferred_after: after.preferred,
        changes: rows.flatMap(([a, b], i) => a === b ? [] : [{ id: ids[i], before: a, after: b }]),
        details_changed: ids.filter((_, i) =>
          JSON.stringify(before.details[i]) !== JSON.stringify(after.details[i])),
      };
    }
    const expanded = [];
    for (const [i, [before, after]] of rows.entries()) {
      if (before !== "allowed" && after === "allowed") expanded.push(mode ? i : ids[i]);
    }
    summary.checked = rows.length;
    summary.newly_allowed_count = expanded.length;
    if (mode) {
      summary.first_newly_allowed = expanded[0] ?? null;
      summary.last_newly_allowed = expanded.at(-1) ?? null;
    } else {
      summary.newly_allowed = expanded.sort();
    }
    return { summary, rows, exitCode: guard && expanded.length ? 6 : 0 };
  } catch {
    throw new Error("Comparison failed. Check inputs, native and WASI builds and matching verdicts.");
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  try {
    const { summary, exitCode } = compare(process.argv.slice(2));
    console.log(JSON.stringify(summary));
    process.exitCode = exitCode;
  } catch (error) {
    console.error(error.message === usage ? usage :
      "Comparison failed. Check inputs, native and WASI builds and matching verdicts.");
    process.exitCode = 2;
  }
}
