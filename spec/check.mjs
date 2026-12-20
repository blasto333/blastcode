// Node 24. All files are data. No program, provider or model runs here.
import { closeSync, constants, fstatSync, openSync, readSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { describeChanges } from "./changes.mjs";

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

function bound(range, version, output = false) {
  const fields = ["min", "max"];
  if (version >= 2) fields.push("unit");
  if (output && version === 3) fields.push("allowMissing");
  exact(range, fields, "range");
  if (version >= 2) {
    requireThat(typeof range.unit === "string" && id.test(range.unit), "Check unit ID.");
  }
  if (output && version === 3) {
    requireThat(typeof range.allowMissing === "boolean", "Set allowMissing to true or false.");
  }
  number(range.min, { min: 0, max: u32 }, "Minimum");
  number(range.max, { min: range.min, max: u32 }, "Maximum");
}

// Absence is an explicit result of a successful call, never a default.
function outcome(value, output, label) {
  if (output.allowMissing && record(value)) {
    exact(value, ["missing"], label + " result");
    requireThat(value.missing === true, "Use only true for a missing result.");
    return;
  }
  number(value, output, label);
}

function inputs(spec, values) {
  const keys = Object.keys(spec.inputs);
  exact(values, keys, "example inputs");
  for (const key of keys) number(values[key], spec.inputs[key], key);
}

function validate(spec) {
  exact(spec, [...header, "purpose", "inputs", "output", "examples"], "spec");
  requireThat([1, 2, 3].includes(spec.version) && typeof spec.operation === "string" &&
    /^[a-z][a-z0-9_.-]{0,63}$/.test(spec.operation), "Check spec version and operation ID.");
  number(spec.revision, { min: 1, max: u32 }, "Revision");
  requireThat(line(spec.purpose), "Provide a short purpose.");
  requireThat(record(spec.inputs) && Object.keys(spec.inputs).length <= 16, "Use up to 16 named inputs.");
  for (const [name, range] of Object.entries(spec.inputs)) {
    requireThat(id.test(name), "Check input name.");
    bound(range, spec.version);
  }
  bound(spec.output, spec.version, true);
  requireThat(Array.isArray(spec.examples) && spec.examples.length >= 1 &&
    spec.examples.length <= 64, "Provide 1 to 64 examples.");
  const seen = new Map();
  for (const row of spec.examples) {
    exact(row, ["id", "rule", "inputs", "expected"], "example");
    requireThat(typeof row.id === "string" && id.test(row.id) && !seen.has(row.id) &&
      line(row.rule), "Use a unique example ID and a short rule.");
    inputs(spec, row.inputs);
    outcome(row.expected, spec.output, row.id);
    for (const prior of seen.values()) {
      requireThat(!isDeepStrictEqual(prior.inputs, row.inputs), "Repeated or contradictory example inputs.");
    }
    seen.set(row.id, row);
  }
  return seen;
}

// The first two spec formats share the same measured report format.
function measurementVersion(spec) {
  return spec.version === 3 ? 3 : 2;
}

// A runner only needs the public interface and arguments, never the answers.
function plan(spec) {
  const { operation, revision, inputs, output, examples } = spec;
  return {
    version: measurementVersion(spec), operation, revision, inputs, output,
    cases: examples.map(({ id, inputs }) => ({ id, inputs })),
  };
}

function matchHeader(spec, other, version) {
  requireThat(other.version === version && other.operation === spec.operation && other.revision === spec.revision,
    "Check the file version, operation and revision.");
}

function proposal(spec, draft) {
  exact(draft, [...header, "scenario", "inputs", "question"], "proposal");
  matchHeader(spec, draft, spec.version);
  requireThat(typeof draft.scenario === "string" && id.test(draft.scenario) &&
    line(draft.question), "Check proposal ID and question.");
  inputs(spec, draft.inputs);
  for (const row of spec.examples) {
    requireThat(row.id !== draft.scenario && !isDeepStrictEqual(row.inputs, draft.inputs),
      "A proposal must use a new example ID and new inputs.");
  }
}

function replay(spec, cases, report, target) {
  // Pin the expected target independently. Never fall back to ID-only reports
  // when checking a measured target or a spec with units.
  if (target) {
    exact(report, [...header, "target", "inputs", "output", "results"], "target report");
    matchHeader(spec, report, measurementVersion(spec));
    requireThat(report.target === target, "Wrong measurement target.");
    requireThat(isDeepStrictEqual(report.inputs, spec.inputs) && isDeepStrictEqual(report.output, spec.output),
      "The reported names, limits, units or missing value policy differ from the spec.");
  } else {
    requireThat(spec.version === 1 && report?.version === 1, "Select a target with --target for measured reports.");
    exact(report, [...header, "results"], "report");
    matchHeader(spec, report, 1);
    console.error("Version 1 checks answers by ID only. Use --target with a version 2 report to verify inputs.");
  }
  requireThat(Array.isArray(report.results) && report.results.length === cases.size,
    "Provide exactly one result per example.");
  const actual = new Map();
  for (const row of report.results) {
    exact(row, target ? ["id", "inputs", "actual"] : ["id", "actual"], "result");
    requireThat(cases.has(row.id) && !actual.has(row.id), "Unknown or repeated result ID.");
    const example = cases.get(row.id);
    if (target) {
      // Only describe validated arguments. Never echo arbitrary report fields.
      inputs(spec, row.inputs);
      const differences = Object.keys(example.inputs).sort()
        .filter(name => row.inputs[name] !== example.inputs[name])
        .map(name => "Report used " + name + "=" + row.inputs[name] + ", spec requires " + name + "=" + example.inputs[name]);
      if (differences.length) {
        throw new Error("Different inputs for example " + row.id + ". " + differences.join(". ") + ".");
      }
    }
    outcome(row.actual, spec.output, row.id);
    actual.set(row.id, row.actual);
  }
  return actual;
}

// Validate both reports in full before displaying any comparisons. The old
// program's behavior is evidence, never the authority for a new decision.
function compare(spec, cases, [sourceTarget, sourceFile, candidateTarget, candidateFile]) {
  const source = replay(spec, cases, load(sourceFile), sourceTarget);
  const candidate = replay(spec, cases, load(candidateFile), candidateTarget);
  const mismatches = [];
  for (const id of [...cases.keys()].sort()) {
    const { inputs, expected } = cases.get(id);
    const before = source.get(id);
    const after = candidate.get(id);
    if (!isDeepStrictEqual(before, expected) || !isDeepStrictEqual(after, expected)) {
      mismatches.push({ id, inputs, expected, source: before, candidate: after });
    }
  }
  const targets = { sourceTarget, candidateTarget };
  return mismatches.length ? [4, { state: "mismatch", ...targets, mismatches }]
    : [0, { state: "examples-match", ...targets, examples: cases.size }];
}

function run([file, ...args]) {
  const usage = "Usage: node spec/check.mjs SPEC [--against BASE] [--plan | --results REPORT [--target ID] | --proposal DRAFT | --compare SOURCE_ID SOURCE_REPORT CANDIDATE_ID CANDIDATE_REPORT]";
  requireThat(file && !file.startsWith("--"), usage);
  const options = new Map();
  while (args.length) {
    const flag = args.shift();
    requireThat(!options.has(flag), usage);
    if (flag === "--plan") {
      options.set(flag, true);
      continue;
    }
    if (flag === "--compare") {
      const pair = args.splice(0, 4);
      requireThat(pair.length === 4 && pair.every(value => value && !value.startsWith("--")) &&
        id.test(pair[0]) && id.test(pair[2]) && pair[0] !== pair[2], usage);
      options.set(flag, pair);
      continue;
    }
    const value = args.shift();
    requireThat(["--against", "--results", "--proposal", "--target"].includes(flag) &&
      value && !value.startsWith("--"), usage);
    options.set(flag, value);
  }
  const target = options.get("--target");
  requireThat(!target || (id.test(target) && options.has("--results")), usage);
  requireThat(["--proposal", "--results", "--plan", "--compare"].filter(flag => options.has(flag)).length <= 1, usage);
  const candidate = {};
  const spec = load(file, candidate);
  const cases = validate(spec);
  let changes = [];
  if (options.has("--against")) {
    const original = {};
    const baseline = load(options.get("--against"), original);
    requireThat(original.file !== candidate.file, "Read the baseline from an independent file.");
    validate(baseline);
    changes = describeChanges(baseline, spec);
  }
  // Keep the reviewer's old and new answers out of runner and proposal output.
  if (options.has("--proposal")) {
    const draft = load(options.get("--proposal"));
    proposal(spec, draft);
    return [3, { state: "review-needed", scenario: draft.scenario,
      changes: changes.length ? ["Review the baseline changes separately."] : [] }];
  }
  if (options.has("--plan")) {
    return changes.length ? [3, { state: "review-needed" }] : [0, plan(spec)];
  }
  if (changes.length) return [3, { state: "review-needed", changes }];
  if (options.has("--compare")) return compare(spec, cases, options.get("--compare"));
  if (!options.has("--results")) return [0, { state: "valid", examples: cases.size }];
  const actual = replay(spec, cases, load(options.get("--results")), target);
  const failed = [...cases.keys()].filter(id => !isDeepStrictEqual(actual.get(id), cases.get(id).expected));
  const result = target ? { target } : {};
  return failed.length ? [4, { state: "mismatch", ...result, failed: failed.sort() }]
    : [0, { state: "examples-match", ...result, examples: cases.size }];
}

try {
  const [status, report] = run(process.argv.slice(2));
  console.log(JSON.stringify(report));
  process.exitCode = status;
} catch (error) {
  console.log(JSON.stringify({ state: "invalid", message: error.message }));
  process.exitCode = 1;
}
