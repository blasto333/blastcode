// Convert source, observations, or both. Only --verify runs the checked draft.
import { spawnSync } from "node:child_process";
import {
  closeSync, constants, fstatSync, mkdirSync, mkdtempSync, openSync, readSync,
  rmSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { infer } from "./infer.mjs";
import { importSource } from "./source.mjs";
import { verify } from "./verify.mjs";

const root = fileURLToPath(new URL("../../../", import.meta.url));
const usage = "Use convert.mjs NEW_DIR [--source FILE.php] [--observed FILE.json] [--cli CLI] [--verify]";
function requireThat(ok, message) {
  if (!ok) throw new Error(message);
}

function observations(path) {
  const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  try {
    const file = fstatSync(fd);
    requireThat(file.isFile() && file.size <= 64 * 1024, "Use a regular observations file up to 64 KiB.");
    const data = Buffer.alloc(file.size);
    requireThat(readSync(fd, data, 0, data.length, 0) === data.length, "Incomplete observations.");
    try {
      const text = new TextDecoder("utf-8", { fatal: true }).decode(data);
      // JSON.parse collapses duplicate keys. Count object members outside
      // strings before parsing and compare with the remaining member count.
      let members = text.replace(/"(?:[^"\\]|\\.)*"/g, "").split(":").length - 1;
      const parsed = JSON.parse(text, (key, value, context) => {
        if (typeof value === "number" && !/^(0|[1-9][0-9]{0,9})$/.test(context.source)) {
          throw Error("Expected an unsigned decimal");
        }
        if (value && typeof value === "object" && !Array.isArray(value)) members -= Object.keys(value).length;
        return value;
      });
      requireThat(members === 0, "Duplicate key");
      return parsed;
    } catch {
      throw new Error("Use valid UTF-8 JSON with unique keys and whole unsigned numbers.");
    }
  } finally {
    closeSync(fd);
  }
}

function checkSource(cli, source) {
  const cwd = mkdtempSync(join(tmpdir(), "blasto-inspect-"));
  try {
    writeFileSync(join(cwd, "app.blasto"), source, { flag: "wx", mode: 0o600 });
    const doc = spawnSync(cli, ["doc", "app.blasto", "--json"], {
      cwd, timeout: 30000, encoding: "utf8", maxBuffer: 4 * 1024 * 1024,
    });
    requireThat(doc.status === 0, "Blasto rejected the draft. Check function names and argument types.");
    const report = JSON.parse(doc.stdout);
    requireThat(report.ok && report.schema === "blasto.doc.v1", "Expected checked Blasto signatures.");
    return report.functions;
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}

function calculator(cli, imported, data, expression) {
  const { name, inputs, cases } = data;
  const signature = type => inputs.map(id => id + ": " + type).join(", ");
  const args = inputs.join(", ");
  const params = signature("u32");
  let code;
  if (imported) {
    const functions = checkSource(cli, imported);
    const wanted = "function " + name + "(" + signature("i64") + "): i64";
    requireThat(functions.some(fn => fn.signature === wanted && fn.pure),
      "Match the observed function and parameter names in order to a pure PHP int function.");
    const stub = "function main(): void {}\n";
    requireThat(imported.endsWith(stub), "Unknown imported entry point. Review the source separately.");
    code = imported.slice(0, -stub.length);
  } else {
    code = "/// Draft from observed examples. Check new cases before use.\n" +
      "function " + name + "(" + params + "): u32 {\n    return " + expression + ";\n}\n\n";
  }
  // Never change the imported signature or use evidence text as executable code.
  let adapter = "preview";
  while ([...inputs, name].includes(adapter) || code.includes("function " + adapter + "(")) adapter += "X";
  const call = imported ? "u32(" + name + "(" + inputs.map(id => "i64(" + id + ")").join(", ") + "))" :
    name + "(" + args + ")";
  code += '@GET("/calculate", "result")\nfunction ' + adapter + "(" + params + "): u32 {\n" +
    "    return " + call + ";\n}\n\n";
  for (const row of cases) {
    code += "test(" + adapter + "(" + row.values.join(", ") + ") === " + row.expected + ");\n";
  }
  return code + "\nfunction main(" + params + "): void {\n    console.log(" + adapter + "(" + args + "));\n}\n";
}

function convert([out, ...params]) {
  const flags = new Map();
  const verifyRequested = params.at(-1) === "--verify";
  if (verifyRequested) params.pop();
  while (params.length) {
    const key = params.shift();
    const value = params.shift();
    requireThat(["--source", "--observed", "--cli"].includes(key) && value && !flags.has(key), usage);
    flags.set(key, value);
  }
  requireThat(out && !out.startsWith("-") && (flags.has("--source") || flags.has("--observed")), usage);
  const cli = resolve(flags.get("--cli") ?? join(root, "target/release/blasto"));
  const imported = flags.has("--source") ? importSource(cli, flags.get("--source")) : null;
  const data = flags.has("--observed") ? observations(flags.get("--observed")) : null;
  const result = flags.has("--observed") ? infer(data) : null;
  const questions = [...(data?.questions ?? [])];
  if (!data) questions.push("What should this function return for two different inputs?");
  if (data && !imported) {
    if (result.count === 0) questions.push("Which rule or input is missing from the simple calculator?");
    if (result.count > 1) questions.push(result.next ?
      "What does the original app show for " + result.next.values.join(", ") + "?" :
      "Which rule should apply when the examples fit several formulas?");
  }
  if (data && new Set(data.cases.map(row => row.values.join(","))).size < 2) {
    questions.push("Can you record a second example with different inputs?");
  }

  // Observations are tests for supplied source, never a license to change it.
  const draft = Boolean(data && (imported || !questions.length));
  const code = draft ? calculator(cli, imported, data, result.candidates[0]) : imported;
  const functions = code ? checkSource(cli, code) : [];
  const report = {
    schema: "blasto.migration.v1",
    origin: imported ? (data ? "source-and-observations" : "source") : "observations",
    state: draft ? "untested-draft" : imported ? "source-only" : "needs-evidence",
    requires_review: true, questions, signatures: functions.map(fn => fn.signature),
    observation_count: data?.cases.length ?? 0,
    search: imported ? null : result,
  };
  mkdirSync(out, { mode: 0o700 });
  const save = (file, text) => writeFileSync(join(out, file), text, { flag: "wx", mode: 0o600 });
  if (code) save("app.blasto", code);
  if (data) save("observations.json", JSON.stringify(data, null, 2) + "\n");
  if (verifyRequested && draft && !questions.length) {
    try {
      verify(cli, resolve(out), code, data);
    } catch (error) {
      report.state = "verification-failed";
      save("review.json", JSON.stringify(report, null, 2) + "\n");
      throw error;
    }
    report.state = "observations-matched";
    console.log("Matched " + data.cases.length + " observations on native, WASI and the Worker module. Review preview/ locally.");
  } else {
    console.log(report.state + ". Read review.json locally. No program was run.");
  }
  save("review.json", JSON.stringify(report, null, 2) + "\n");
  if (result?.next && !imported) console.log("Try these inputs in the original app: " + result.next.values.join(", "));
  if (!draft || questions.length) process.exitCode = 3;
}

try {
  convert(process.argv.slice(2));
} catch (error) {
  console.error(error.code ? "Check input files, compiler path and that the output directory is new." : error.message);
  process.exitCode = 1;
}
