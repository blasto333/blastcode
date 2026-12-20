// Each scenario starts fresh. Case order is immaterial, step order is binding.
import { isDeepStrictEqual } from "node:util";
import { bound, checkHeader, exact, header, id, line, number, readJson, record, requireThat } from "./data.mjs";

const fields = [...header, "state", "actions", "output"];

function declarations(ranges, minimum, label) {
  requireThat(record(ranges) && Object.keys(ranges).length >= minimum && Object.keys(ranges).length <= 16,
    "Use " + minimum + " to 16 names for " + label + ".");
  for (const [name, range] of Object.entries(ranges)) {
    requireThat(id.test(name), "Check name in " + label + ".");
    bound(range, 4);
  }
}

function values(data, ranges, label) {
  exact(data, Object.keys(ranges), label);
  for (const name of Object.keys(ranges)) number(data[name], ranges[name], label + " " + name);
}

function scenario({ id, initial, steps }) {
  return { id, initial, steps: steps.map(({ action, inputs }) => ({ action, inputs })) };
}

export function workflowPlan({ version, operation, revision, state, actions, output, examples }) {
  return { version, operation, revision, state, actions, output, cases: examples.map(scenario) };
}

export function validatePlan(plan) {
  return validate(plan, false);
}

export function validateWorkflow(spec) {
  return validate(spec, true);
}

// Starting from the same values, identical calls must agree up to the point
// where the scenarios diverge. A shorter scenario can stop along the way.
function checkSharedSteps(row, prior) {
  if (!isDeepStrictEqual(row.initial, prior.initial)) return;
  requireThat(row.expected === prior.expected, "Conflicting starting outputs.");
  for (let i = 0; i < Math.min(row.steps.length, prior.steps.length); i++) {
    const a = row.steps[i];
    const b = prior.steps[i];
    if (a.action !== b.action || !isDeepStrictEqual(a.inputs, b.inputs)) return;
    requireThat(a.expected === b.expected && isDeepStrictEqual(a.state, b.state),
      "Conflicting expectations for " + row.id + " and " + prior.id + " at step " + (i + 1) + ".");
  }
  requireThat(row.steps.length !== prior.steps.length, "Repeated scenario.");
}

function validate(data, decisions) {
  exact(data, [...fields, ...(decisions ? ["purpose", "examples"] : ["cases"])], "workflow");
  checkHeader(data, [4]);
  if (decisions) requireThat(line(data.purpose), "Provide a short purpose.");
  declarations(data.state, 1, "state");
  requireThat(record(data.actions) && Object.keys(data.actions).length >= 1 &&
    Object.keys(data.actions).length <= 16, "Use 1 to 16 actions.");
  for (const [action, inputs] of Object.entries(data.actions)) {
    requireThat(id.test(action), "Check action name.");
    declarations(inputs, 0, "action inputs");
  }
  bound(data.output, 4);
  const rows = decisions ? data.examples : data.cases;
  requireThat(Array.isArray(rows) && rows.length >= 1 && rows.length <= 16, "Provide 1 to 16 scenarios.");
  const seen = new Map();
  for (const row of rows) {
    exact(row, decisions ? ["id", "rule", "initial", "expected", "steps"] : ["id", "initial", "steps"], "scenario");
    requireThat(typeof row.id === "string" && id.test(row.id) && !seen.has(row.id), "Use a unique scenario ID.");
    values(row.initial, data.state, "initial state");
    if (decisions) {
      requireThat(line(row.rule), "Provide a short rule.");
      number(row.expected, data.output, "Initial output");
    }
    requireThat(Array.isArray(row.steps) && row.steps.length >= 1 && row.steps.length <= 32,
      "Provide 1 to 32 steps per scenario.");
    for (const step of row.steps) {
      exact(step, decisions ? ["action", "inputs", "state", "expected"] : ["action", "inputs"], "step");
      requireThat(typeof step.action === "string" && Object.hasOwn(data.actions, step.action), "Unknown action.");
      values(step.inputs, data.actions[step.action], "action inputs");
      if (decisions) {
        values(step.state, data.state, "expected state");
        number(step.expected, data.output, "Expected output");
      }
    }
    for (const prior of seen.values()) checkSharedSteps(row, prior);
    seen.set(row.id, row);
  }
  return seen;
}

// Verify the entire record of calls before comparing any observed values.
function observations(spec, cases, target, file) {
  requireThat(target, "Select a workflow target with --target.");
  const report = readJson(file);
  exact(report, [...fields, "target", "results"], "workflow report");
  requireThat(report.target === target, "Wrong measurement target.");
  requireThat(fields.every(key => isDeepStrictEqual(report[key], spec[key])),
    "Check workflow version, operation, revision, ranges and actions.");
  requireThat(Array.isArray(report.results) && report.results.length === cases.size,
    "Provide exactly one result per scenario.");
  const results = new Map();
  for (const row of report.results) {
    exact(row, ["id", "initial", "actual", "steps"], "workflow result");
    requireThat(cases.has(row.id) && !results.has(row.id), "Unknown or repeated scenario ID.");
    const example = cases.get(row.id);
    requireThat(isDeepStrictEqual(row.initial, example.initial), "Different initial state for " + row.id + ".");
    number(row.actual, spec.output, "Initial output");
    requireThat(Array.isArray(row.steps) && row.steps.length === example.steps.length,
      "Different step count for " + row.id + ".");
    for (const [index, step] of row.steps.entries()) {
      const label = row.id + " step " + (index + 1);
      exact(step, ["action", "inputs", "state", "actual"], label);
      const call = example.steps[index];
      requireThat(step.action === call.action && isDeepStrictEqual(step.inputs, call.inputs),
        "Different action or inputs for " + label + ".");
      values(step.state, spec.state, label);
      number(step.actual, spec.output, label + " output");
    }
    results.set(row.id, row);
  }
  return results;
}

function snapshot(row, index) {
  const value = index === 0 ? row : row.steps[index - 1];
  return { state: index === 0 ? row.initial : value.state, output: value.expected ?? value.actual };
}

export function checkWorkflow(spec, cases, [sourceTarget, sourceFile, candidateTarget, candidateFile]) {
  const source = observations(spec, cases, sourceTarget, sourceFile);
  const candidate = candidateTarget && observations(spec, cases, candidateTarget, candidateFile);
  const targets = candidate ? { sourceTarget, candidateTarget } : { target: sourceTarget };
  const mismatches = [];
  for (const id of [...cases.keys()].sort()) {
    const row = cases.get(id);
    for (let step = 0; step <= row.steps.length; step++) {
      const expected = snapshot(row, step);
      const before = snapshot(source.get(id), step);
      const after = candidate && snapshot(candidate.get(id), step);
      if (isDeepStrictEqual(before, expected) && (!candidate || isDeepStrictEqual(after, expected))) continue;
      const difference = { id, step };
      if (step > 0) {
        const { action, inputs } = row.steps[step - 1];
        Object.assign(difference, { action, inputs });
      }
      const observed = candidate ? { source: before, candidate: after } : { actual: before };
      mismatches.push({ ...difference, expected, ...observed });
    }
  }
  return mismatches.length ? [4, { state: "mismatch", ...targets, mismatches }]
    : [0, { state: "examples-match", ...targets, examples: cases.size }];
}
