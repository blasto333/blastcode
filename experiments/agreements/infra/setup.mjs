// Source-only experiment. No cloud credentials, deployment or command from an app.
import { execFileSync } from "node:child_process";
import {
  closeSync, constants, fstatSync, lstatSync, mkdirSync, mkdtempSync, openSync, readFileSync,
  readSync, renameSync, rmSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { cloudflare } from "./cloudflare.mjs";
import { aws } from "./aws.mjs";
import { inventory } from "./inventory.mjs";
import { discover } from "./discover.mjs";
import { catalog, refresh } from "./knowledge.mjs";
import { parse, promptFor, validateAdvice, askOllama, responseSchema } from "./advisor.mjs";
import { changes, proposed, questionsFor, validate } from "./spec.mjs";

const root = fileURLToPath(new URL("../../../", import.meta.url));
const providers = { cloudflare, aws };
const help = [
  "node setup.mjs scan PROJECT [--aws DIRECTORY] [--cloudflare DIRECTORY]",
  "node setup.mjs refresh NEW_FILE [--previous SNAPSHOT]",
  "node setup.mjs start NAME GOAL NEW_FILE",
  "node setup.mjs prompt SOURCE SPEC [--route PATH] [--scan PROJECT] [--cli CLI]",
  "node setup.mjs schema SOURCE SPEC [--route PATH] [--cli CLI]",
  "node setup.mjs interview SOURCE SPEC NEW_FILE [--cli CLI]",
  "node setup.mjs suggest SOURCE SPEC NEW_DIR (--reply FILE | --ollama MODEL) [--route PATH] [--scan PROJECT] [--cli CLI]",
  "node setup.mjs check SOURCE SPEC [--against ORIGINAL] [--cli CLI]",
  "node setup.mjs build SOURCE SPEC NEW_DIR [--against ORIGINAL] [--cli CLI]",
].join("\n");

function requireThat(ok, message = help) {
  if (!ok) throw Error(message);
}
function options(args, allowed) {
  const flags = Object.create(null);
  while (args.length) {
    const [key, value] = args.splice(0, 2);
    requireThat(allowed.includes(key) && value && !Object.hasOwn(flags, key));
    flags[key] = value;
  }
  return flags;
}
const json = data => JSON.stringify(data, null, 2) + "\n";
const print = data => process.stdout.write(json(data));
const write = (path, value) => writeFileSync(path, value, { mode: 0o600, flag: "wx" });
function saveSpec(path, spec) {
  const content = json(spec);
  requireThat(Buffer.byteLength(content) <= 65536, "Reduce the specification to 64 KiB.");
  write(path, content);
}

function snapshot(path, max = 65536) {
  const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  try {
    const stat = fstatSync(fd);
    requireThat(stat.isFile() && stat.size <= max, "Use a small regular input file.");
    const bytes = Buffer.alloc(stat.size + 1);
    requireThat(readSync(fd, bytes) === stat.size, "Input changed. Retry with a stationary copy.");
    return new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(0, stat.size));
  } finally {
    closeSync(fd);
  }
}
function read(path) {
  try { return parse(snapshot(path)); }
  catch { throw Error("Use UTF-8 JSON with unique keys and unsigned whole numbers, up to 64 KiB."); }
}

function fresh(path) {
  try { lstatSync(path); }
  catch (error) { if (error.code === "ENOENT") return; throw error; }
  throw Error("Choose an unused destination.");
}

function compile(source, cli, dest) {
  requireThat(source.endsWith(".blasto"), "Choose a .blasto program.");
  const app = join(dest, "app.blasto");
  write(app, snapshot(source, 1024 * 1024));
  try {
    execFileSync(cli, ["build", app, "--emit=worker", "--release", "-o", "worker"],
      { cwd: dest, timeout: 90000, stdio: "pipe" });
  } catch {
    throw Error("Build failed. Check the Blasto binary, GET routes and WASI target with blasto doctor.");
  }
  return read(join(dest, "worker/routes.json"));
}

function nodeWorker(worker) {
  const cfImport = "import program from './program.wasm'";
  requireThat(worker.startsWith(cfImport), "Check the Worker template import.");
  const nodeImport = "import { readFileSync } from 'node:fs'\n" +
    "const program = new WebAssembly.Module(readFileSync(new URL('./program.wasm', import.meta.url)))";
  return worker.replace(cfImport, nodeImport);
}

function hosts(stage, program, routes, spec) {
  const wasm = readFileSync(join(program, "worker/program.wasm"));
  const template = readFileSync(join(root, "src/worker.mjs.template"), "utf8");
  const wasi = readFileSync(join(root, "src/wasi.mjs.template"), "utf8");
  const worker = template.replace("__BLASTO_WASI__", () => wasi)
    .replace("__BLASTO_ROUTES__", () => JSON.stringify(routes));
  const report = {};
  for (const [name, make] of Object.entries(providers)) {
    const dir = join(stage, name);
    mkdirSync(dir, { mode: 0o700 });
    const { files, resources, notes } = make(spec);
    report[name] = { resources, notes };
    for (const [file, content] of Object.entries(files)) write(join(dir, file), content);
    const runtime = join(dir, "runtime");
    mkdirSync(runtime, { mode: 0o700 });
    write(join(runtime, "program.wasm"), wasm);
    write(join(runtime, "worker.mjs"), name === "aws" ? nodeWorker(worker) : worker);
  }
  return report;
}

function verify(stage, routes, promises) {
  // Adapt only the static Wasm import for Node. Test each host's own files.
  const check = join(stage, "check");
  mkdirSync(check);
  const cloud = join(stage, "cloudflare");
  mkdirSync(join(check, "runtime"));
  write(join(check, "index.mjs"), readFileSync(join(cloud, "index.mjs")));
  write(join(check, "runtime/program.wasm"), readFileSync(join(cloud, "runtime/program.wasm")));
  write(join(check, "runtime/worker.mjs"), nodeWorker(readFileSync(join(cloud, "runtime/worker.mjs"), "utf8")));
  try {
    return JSON.parse(execFileSync(process.execPath, [join(root, "experiments/agreements/infra/verify.mjs"), stage],
      { input: JSON.stringify({ routes, promises }), timeout: 15000, encoding: "utf8", stdio: "pipe" }));
  } catch {
    throw Error("Could not run the examples on both hosts. Check time, input and output limits.");
  } finally {
    rmSync(check, { recursive: true, force: true });
  }
}

async function run([action, ...args]) {
  if (!action || action === "--help") return console.log(help);
  if (action === "scan") {
    const project = args.shift();
    const flags = options(args, ["--cloudflare", "--aws"]);
    const result = discover(project);
    result.inventory = {};
    for (const provider of Object.keys(providers)) {
      const folder = flags["--" + provider];
      result.inventory[provider] = folder ? inventory(folder, provider) :
        { found: [], warnings: ["Unknown. No inventory supplied."] };
    }
    return print(result);
  }
  if (action === "refresh") {
    const target = args.shift();
    requireThat(target);
    fresh(target);
    const flags = options(args, ["--previous"]);
    const previous = flags["--previous"] ? read(flags["--previous"]) : [];
    requireThat(Array.isArray(previous), "Expected a saved list of page checks.");
    const current = await refresh();
    for (const row of current) {
      const prior = previous.find(p => p?.url === row.url && p.status === "reachable");
      row.review = row.status !== "reachable" ? "unavailable" : !prior ? "first-check" :
        row.digest === prior.digest ? "unchanged" : "page-changed";
    }
    write(target, json(current));
    print(current.map(({ url, review }) => ({ url, review })));
    if (current.some(row => row.status !== "reachable")) process.exitCode = 3;
    return;
  }
  if (action === "start") {
    const [name, goal, file] = args;
    requireThat(args.length === 3);
    saveSpec(file, validate({ name, goal, needs: ["http"], promises: [], questions: [] }, []));
    return;
  }
  requireThat(["prompt", "schema", "interview", "suggest", "check", "build"].includes(action));
  const source = args.shift(), path = args.shift();
  const takesDir = action === "suggest" || action === "build" || action === "interview";
  const output = takesDir ? args.shift() : null;
  requireThat(source && path && (!takesDir || (output && !output.startsWith("--"))));
  if (output) fresh(output);
  const flags = options(args, action === "suggest" ? ["--cli", "--reply", "--ollama", "--scan", "--route"] :
    action === "prompt" ? ["--cli", "--scan", "--route"] : action === "schema" ? ["--cli", "--route"] :
    action === "interview" ? ["--cli"] : ["--cli", "--against"]);
  const cli = resolve(flags["--cli"] ?? join(root, "target/release/blasto"));
  const temp = mkdtempSync(join(tmpdir(), "blasto-spec-"));
  let stage;
  try {
    const routes = compile(source, cli, temp);
    const spec = validate(read(path), routes);
    const context = { goal: spec.goal, needs: spec.needs, routes, catalog };
    if (flags["--route"]) {
      context.routes = routes.filter(row => row.path === flags["--route"]);
      requireThat(context.routes.length === 1, "Choose one declared GET path.");
    }
    if (flags["--scan"]) context.hints = discover(flags["--scan"]).evidence.map(item => item.need);
    if (action === "schema") return print(responseSchema(context.routes));
    if (action === "prompt") return console.log(promptFor(context));
    if (action === "interview") {
      const { interview } = await import("./interview.mjs");
      console.error("Check each rule and expected answer. Blank or defer leaves a decision open.");
      for (const row of spec.decisions ?? []) console.error(json(row));
      const lines = createInterface({ input: process.stdin, crlfDelay: Infinity, terminal: false });
      const iterator = lines[Symbol.asyncIterator]();
      try {
        const candidate = await interview(spec, routes, async question => {
          process.stderr.write(question + " ");
          const next = await iterator.next();
          requireThat(!next.done, "Input ended before review. No file was written.");
          return next.value.trim();
        });
        saveSpec(output, validate({ ...candidate, routes }, routes));
        return print({ state: "draft", questions: questionsFor(candidate, routes) });
      } finally {
        lines.close();
      }
    }
    if (action === "suggest") {
      requireThat(Boolean(flags["--ollama"]) !== Boolean(flags["--reply"]));
      const draft = flags["--reply"] ? validateAdvice(read(flags["--reply"]), context) :
        await askOllama(context, flags["--ollama"]);
      const candidate = validate(proposed(spec, draft), routes);
      mkdirSync(output, { mode: 0o700 });
      write(join(output, "advice.json"), json(draft));
      saveSpec(join(output, "candidate.json"), candidate);
      return print({ state: "suggestion-only", questions: questionsFor(candidate, routes) });
    }
    const changed = flags["--against"] ? changes(validate(read(flags["--against"]), routes), spec) : [];
    const questions = questionsFor(spec, routes);
    if (!spec.routes) questions.push("Review the GET signatures with interview before building.");
    if (changed.length || questions.length) {
      process.exitCode = 3;
      return print({ state: "review-needed", changed, questions });
    }
    stage = mkdtempSync(join(output ? dirname(resolve(output)) : temp, ".blasto-preview-"));
    const plans = hosts(stage, temp, routes, spec);
    const results = verify(stage, routes, spec.promises);
    const ok = results.length === spec.promises.length && results.every(row => row.aws && row.cloudflare);
    const report = { state: ok ? "examples-match" : "mismatch", results, plans,
      sources: catalog.filter(entry => spec.needs.includes(entry.need) || (spec.secrets?.length && entry.need === "secret")) };
    if (!ok) report.failedExamples = results.flatMap((row, i) =>
      row.aws && row.cloudflare ? [] : [{ example: i + 1, path: spec.promises[i].path }]);
    print(report);
    if (!ok) process.exitCode = 4;
    else if (output) {
      write(join(stage, "report.json"), json(report));
      // Reserve the destination without overwriting another process's work.
      mkdirSync(output, { mode: 0o700 });
      for (const part of ["aws", "cloudflare", "report.json"]) renameSync(join(stage, part), join(output, part));
    }
  } finally {
    if (stage) rmSync(stage, { force: true, recursive: true });
    rmSync(temp, { force: true, recursive: true });
  }
}

run(process.argv.slice(2)).catch(error => {
  console.error(error.code ? "Check file paths, permissions and unused destinations." : error.message);
  process.exitCode = 1;
});
