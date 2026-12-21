// Node 24. All files are data. No program, provider or model runs here.
import { isDeepStrictEqual } from "node:util";
import { describeChanges } from "./changes.mjs";
import { bound, checkHeader, exact, header, id, line, number, readJson, record, requireThat } from "./data.mjs";
import { checkWorkflow, validateWorkflow, workflowPlan } from "./workflows.mjs";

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
  return spec?.version === 4 ? validateWorkflow(spec) : validateSingle(spec);
}

function validateSingle(spec) {
  exact(spec, [...header, "purpose", "inputs", "output", "examples"], "spec");
  checkHeader(spec, [1, 2, 3]);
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
      const names = Object.keys(example.inputs).sort();
      if (record(row.inputs)) {
        const missing = names.find(name => !Object.hasOwn(row.inputs, name));
        if (missing) throw new Error("Missing input " + missing + " for example " + row.id + ".");
      }
      inputs(spec, row.inputs);
      const differences = names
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
  const source = replay(spec, cases, readJson(sourceFile), sourceTarget);
  const candidate = replay(spec, cases, readJson(candidateFile), candidateTarget);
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

const usage = "Usage: node spec/check.mjs SPEC [--against BASE] [--plan | --results REPORT [--target ID] | --proposal DRAFT | --compare SOURCE_ID SOURCE_REPORT CANDIDATE_ID CANDIDATE_REPORT] [--json]\n" +
  "       node spec/check.mjs SPEC [--results REPORT --target ID] --also SPEC [--results REPORT --target ID] ... [--json]";

function parse([file, ...args]) {
  requireThat(file && !file.startsWith("--"), usage);
  const options = new Map();
  while (args.length) {
    const flag = args.shift();
    requireThat(!options.has(flag), usage);
    if (flag === "--plan" || flag === "--json") {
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
  return { file, options, target };
}

function failedCases(spec, cases, path, target) {
  const actual = replay(spec, cases, readJson(path), target);
  return [...cases.keys()].filter(id => !isDeepStrictEqual(actual.get(id), cases.get(id).expected)).sort();
}

function run({ file, options, target }) {
  const candidate = {};
  const spec = readJson(file, candidate);
  const cases = validate(spec);
  let changes = [];
  if (options.has("--against")) {
    const original = {};
    const baseline = readJson(options.get("--against"), original);
    requireThat(original.file !== candidate.file, "Read the baseline from an independent file.");
    validate(baseline);
    changes = describeChanges(baseline, spec);
  }
  // Keep the reviewer's old and new answers out of runner and proposal output.
  if (options.has("--proposal")) {
    requireThat(spec.version !== 4, "Proposals cover a single call only.");
    const draft = readJson(options.get("--proposal"));
    proposal(spec, draft);
    return [3, { state: "review-needed", scenario: draft.scenario,
      changes: changes.length ? ["Review the baseline changes separately."] : [] }];
  }
  if (options.has("--plan")) {
    return changes.length ? [3, { state: "review-needed" }] : [0, spec.version === 4 ? workflowPlan(spec) : plan(spec)];
  }
  if (changes.length) return [3, { state: "review-needed", changes }];
  if (spec.version === 4 && (options.has("--results") || options.has("--compare"))) {
    const reports = options.get("--compare") ?? [target, options.get("--results")];
    return checkWorkflow(spec, cases, reports);
  }
  if (options.has("--compare")) return compare(spec, cases, options.get("--compare"));
  if (!options.has("--results")) return [0, { state: "valid", examples: cases.size }];
  const failed = failedCases(spec, cases, options.get("--results"), target);
  const result = target ? { target } : {};
  return failed.length ? [4, { state: "mismatch", ...result, failed }]
    : [0, { state: "examples-match", ...result, examples: cases.size }];
}

// Summaries only name validated rules and examples. Single-file diagnostics can
// include input values, so keep them out of the group even on a late error.
function inspect({ file, options, target }) {
  const item = { file: "invalid", report: "skipped", passed: [], failed: [], skipped: [] };
  let spec, cases;
  try {
    spec = readJson(file);
    cases = validateSingle(spec);
  } catch {
    item.message = "Check this spec separately. Use a single-call spec (versions 1–3).";
    return item;
  }
  item.file = "valid";
  item.operation = spec.operation;
  item.revision = spec.revision;
  const ids = [...cases.keys()];
  if (!target) {
    item.skipped = ids;
    return item;
  }
  item.target = target;
  try {
    item.failed = failedCases(spec, cases, options.get("--results"), target);
  } catch {
    item.report = "invalid";
    item.skipped = ids;
    item.message = "Check this report separately with --results and --target.";
    return item;
  }
  item.report = item.failed.length ? "mismatch" : "examples-match";
  item.passed = ids.filter(id => !item.failed.includes(id));
  return item;
}

function check(args) {
  // Validate the entire command before opening any files.
  const parts = [[]];
  for (const arg of args) {
    if (arg === "--also") {
      requireThat(parts.length < 8, "Check at most 8 specs together.");
      parts.push([]);
    } else parts.at(-1).push(arg);
  }
  const entries = parts.map(parse);
  if (entries.length === 1) return run(entries[0]);
  requireThat(entries.filter(entry => entry.options.has("--json")).length <= 1, usage);
  for (const { options, target } of entries) {
    requireThat([...options.keys()].every(flag => ["--results", "--target", "--json"].includes(flag)) &&
      (!options.has("--results") || target), usage);
  }
  const checks = entries.map(inspect);
  const summary = state => ({ version: 1, state, checks });
  if (checks.some(item => item.file === "invalid" || item.report === "invalid")) return [1, summary("invalid")];
  if (checks.some(item => item.report === "mismatch")) return [4, summary("mismatch")];
  const skipped = checks.filter(item => item.report === "skipped").length;
  if (skipped === checks.length) return [0, summary("valid")];
  return skipped ? [2, summary("partial")] : [0, summary("examples-match")];
}

try {
  const [status, report] = check(process.argv.slice(2));
  console.log(JSON.stringify(report));
  process.exitCode = status;
} catch (error) {
  console.log(JSON.stringify({ state: "invalid", message: error.message }));
  process.exitCode = 1;
}
