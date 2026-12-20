// Node 24. All files are data. No program, provider or model runs here.
import { closeSync, constants, fstatSync, openSync, readSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";

const u32 = 4294967295;
const id = /^[a-z][a-z0-9_-]{0,47}$/;
const header = ["version", "operation", "revision"];

function requireThat(value, message) {
  if (!value) throw new Error(message);
}

function load(path, identity) {
  let fd;
  try {
    fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    const info = fstatSync(fd);
    requireThat(info.isFile() && info.size <= 65536, "size");
    if (identity) identity.file = info.dev + "/" + info.ino;
    const bytes = Buffer.alloc(info.size + 1);
    requireThat(readSync(fd, bytes) === info.size, "size");
    const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(0, info.size));
    // A colon outside a JSON string denotes an object member. A duplicate key
    // (even escaped differently) leaves fewer members after parsing.
    let members = text.replace(/"(?:[^"\\]|\\.)*"/g, "").split(":").length - 1;
    const data = JSON.parse(text, (_, value, context) => {
      if (value && typeof value === "object" && !Array.isArray(value)) members -= Object.keys(value).length;
      if (typeof value === "number") requireThat(/^(0|[1-9]\d*)$/.test(context.source), "integer");
      return value;
    });
    requireThat(members === 0, "keys");
    return data;
  } catch {
    throw new Error("Use a regular UTF-8 JSON file up to 64 KiB with unique keys and unsigned integers.");
  } finally {
    if (fd !== undefined) closeSync(fd);
  }
}

function record(value) {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

function exact(value, keys, label) {
  requireThat(record(value) && Object.keys(value).length === keys.length &&
    keys.every(k => Object.hasOwn(value, k)), "Check fields in " + label + ".");
}

function line(value) {
  return typeof value === "string" && value.trim().length && value.length <= 240 &&
    !/[\p{Cc}\p{Cf}\p{Cs}\u2028\u2029]/u.test(value);
}

function number(value, { min, max }, label) {
  requireThat(Number.isInteger(value) && value >= min && value <= max,
    label + " needs a whole number from " + min + " to " + max + ".");
}

function bound(range) {
  exact(range, ["min", "max"], "range");
  number(range.min, { min: 0, max: u32 }, "Minimum");
  number(range.max, { min: range.min, max: u32 }, "Maximum");
}

function inputs(spec, values) {
  const keys = Object.keys(spec.inputs);
  exact(values, keys, "example inputs");
  for (const key of keys) number(values[key], spec.inputs[key], key);
}

function validate(spec) {
  exact(spec, [...header, "purpose", "inputs", "output", "examples"], "spec");
  requireThat(spec.version === 1 && typeof spec.operation === "string" &&
    /^[a-z][a-z0-9_.-]{0,63}$/.test(spec.operation), "Check version 1 and operation ID.");
  number(spec.revision, { min: 1, max: u32 }, "Revision");
  requireThat(line(spec.purpose), "Provide a short purpose.");
  requireThat(record(spec.inputs) && Object.keys(spec.inputs).length <= 16, "Use up to 16 named inputs.");
  for (const [name, range] of Object.entries(spec.inputs)) {
    requireThat(id.test(name), "Check input name.");
    bound(range);
  }
  bound(spec.output);
  requireThat(Array.isArray(spec.examples) && spec.examples.length >= 1 &&
    spec.examples.length <= 64, "Provide 1 to 64 examples.");
  const seen = new Map();
  for (const row of spec.examples) {
    exact(row, ["id", "rule", "inputs", "expected"], "example");
    requireThat(typeof row.id === "string" && id.test(row.id) && !seen.has(row.id) &&
      line(row.rule), "Use a unique example ID and a short rule.");
    inputs(spec, row.inputs);
    number(row.expected, spec.output, row.id);
    for (const prior of seen.values()) {
      requireThat(!isDeepStrictEqual(prior.inputs, row.inputs), "Repeated or contradictory example inputs.");
    }
    seen.set(row.id, row);
  }
  return seen;
}

function compare(base, spec, cases) {
  const before = validate(base);
  const changes = [];
  for (const key of ["operation", "revision", "purpose", "inputs", "output"]) {
    if (!isDeepStrictEqual(base[key], spec[key])) changes.push("Changed " + key);
  }
  for (const [key, row] of before) {
    if (!cases.has(key)) changes.push("Removed " + key);
    else if (!isDeepStrictEqual(row, cases.get(key))) changes.push("Changed example " + key);
  }
  for (const key of cases.keys()) if (!before.has(key)) changes.push("Added " + key);
  return changes;
}

function matchHeader(spec, other) {
  requireThat(header.every(key => other[key] === spec[key]), "Version, operation and revision must match the spec.");
}

function proposal(spec, draft) {
  exact(draft, [...header, "scenario", "inputs", "question"], "proposal");
  matchHeader(spec, draft);
  requireThat(typeof draft.scenario === "string" && id.test(draft.scenario) &&
    line(draft.question), "Check proposal ID and question.");
  inputs(spec, draft.inputs);
  for (const row of spec.examples) {
    requireThat(row.id !== draft.scenario && !isDeepStrictEqual(row.inputs, draft.inputs),
      "A proposal must use a new example ID and new inputs.");
  }
}

function replay(spec, cases, report) {
  exact(report, [...header, "results"], "report");
  matchHeader(spec, report);
  requireThat(Array.isArray(report.results) && report.results.length === cases.size,
    "Provide exactly one result per example.");
  const remaining = new Set(cases.keys());
  const failed = [];
  for (const row of report.results) {
    exact(row, ["id", "actual"], "result");
    requireThat(remaining.delete(row.id), "Unknown or repeated result ID.");
    number(row.actual, spec.output, row.id);
    if (row.actual !== cases.get(row.id).expected) failed.push(row.id);
  }
  return failed;
}

function run([file, ...args]) {
  const usage = "Usage: node spec/check.mjs SPEC [--against BASE] [--results REPORT | --proposal DRAFT]";
  requireThat(file && !file.startsWith("--"), usage);
  const options = new Map();
  while (args.length) {
    const [flag, path] = args.splice(0, 2);
    requireThat(["--against", "--results", "--proposal"].includes(flag) &&
      path && !path.startsWith("--") && !options.has(flag), usage);
    options.set(flag, path);
  }
  requireThat(!(options.has("--results") && options.has("--proposal")), usage);
  const candidate = {};
  const spec = load(file, candidate);
  const cases = validate(spec);
  let changes = [];
  if (options.has("--against")) {
    const original = {};
    const baseline = load(options.get("--against"), original);
    requireThat(original.file !== candidate.file, "Read the baseline from an independent file.");
    changes = compare(baseline, spec, cases);
  }
  if (options.has("--proposal")) {
    const draft = load(options.get("--proposal"));
    proposal(spec, draft);
    return [3, { state: "review-needed", scenario: draft.scenario, changes }];
  }
  if (changes.length) return [3, { state: "review-needed", changes }];
  if (!options.has("--results")) return [0, { state: "valid", examples: cases.size }];
  const failed = replay(spec, cases, load(options.get("--results")));
  return failed.length ? [4, { state: "mismatch", failed }] : [0, { state: "examples-match", examples: cases.size }];
}

try {
  const [status, report] = run(process.argv.slice(2));
  console.log(JSON.stringify(report));
  process.exitCode = status;
} catch (error) {
  console.log(JSON.stringify({ state: "invalid", message: error.message }));
  process.exitCode = 1;
}
