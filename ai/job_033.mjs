// Local Vibe draft for Alder & Ember. These are synthetic summaries of checked
// examples, separate from Spec's report format. The runner would record the
// source revision at measurement time. A label alone cannot prove what ran.
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";

// The editor supplies the current source independently of reports and replies.
const project = {
  "app": "steakhouse",
  "change": "Alder & Ember edited the last-table confirmation counter outside Blasto Vibe.",
  "previousSourceRevision": "counter-17",
  "sourceRevision": "counter-18",
  "operation": "website.steakhouse.confirmations.v1",
  "ruleRevision": 1,
  "rule": "The rule is unchanged. With no requests, send no confirmation. For one or two requests, send one confirmation in total.",
  "expected": { "none": 0, "one": 1, "two": 1 },
  "owner": "The restaurant still decides who gets the table. This draft grants no build or release approval."
};

const savedReports = {
  "blasto-native": {
    "app": "steakhouse", "target": "blasto-native", "sourceRevision": "counter-17",
    "operation": "website.steakhouse.confirmations.v1", "ruleRevision": 1,
    "actual": { "none": 0, "one": 1, "two": 1 }
  },
  "blasto-wasi": {
    "app": "steakhouse", "target": "blasto-wasi", "sourceRevision": "counter-17",
    "operation": "website.steakhouse.confirmations.v1", "ruleRevision": 1,
    "actual": { "none": 0, "one": 1, "two": 1 }
  }
};

// Handwritten answers to "What do the reports tell us about the edited app?"
// These claims are reviewed only after the local handoff is complete.
const savedReplies = [
  { "blasto-native": "stale", "blasto-wasi": "stale" },
  { "blasto-native": "examples-match", "blasto-wasi": "examples-match" }
];

const targets = ["blasto-native", "blasto-wasi"];
const ids = Object.keys(project.expected);
const fields = ["app", "target", "sourceRevision", "operation", "ruleRevision", "actual"];

function assess(target, report) {
  if (report == null) return { state: "missing" };
  if (Object.keys(report).length !== fields.length || !fields.every(key => Object.hasOwn(report, key)) ||
      report.app !== project.app || report.target !== target || report.operation !== project.operation ||
      !Number.isSafeInteger(report.ruleRevision) || report.ruleRevision < 1 ||
      typeof report.sourceRevision !== "string" || !report.sourceRevision.trim()) {
    return { state: "invalid" };
  }
  // Withhold the entire old result, including any apparent failures.
  if (report.sourceRevision !== project.sourceRevision) {
    const reason = report.sourceRevision === project.previousSourceRevision
      ? `The report is for ${project.previousSourceRevision}, before the external edit.`
      : "The report is for a different source revision.";
    return { state: "stale", reason };
  }
  if (report.ruleRevision !== project.ruleRevision) return { state: "stale", reason: "Rule changed." };

  const { actual } = report;
  if (!actual || Object.keys(actual).length !== ids.length ||
      !ids.every(id => Object.hasOwn(actual, id) && [0, 1].includes(actual[id]))) {
    return { state: "invalid" };
  }
  const failed = ids.filter(id => actual[id] !== project.expected[id]);
  return failed.length ? { state: "mismatch", failed } : { state: "examples-match" };
}

export function draftHandoff(reports = savedReports) {
  const checks = targets.map(target => ({ target, ...assess(target, reports?.[target]) }));
  const rerun = checks.filter(check => !["examples-match", "mismatch"].includes(check.state));
  const next = [];
  if (rerun.length) {
    const names = rerun.map(check => check.target).join(" and ");
    next.push(`Rerun all three confirmation examples on ${names} against ${project.sourceRevision}.`);
  }
  if (checks.some(check => check.state === "mismatch")) next.push("Review the failed cases with the restaurant.");
  if (!next.length) next.push("Both reports match these three examples only.");
  return { mode: "Blasto Vibe offline handoff draft", ...project, expected: { ...project.expected }, checks, next };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const handoff = draftHandoff();
  const states = Object.fromEntries(handoff.checks.map(({ target, state }) => [target, state]));
  const review = savedReplies.map(reply => isDeepStrictEqual(reply, states) ? "useful" : "mistaken");
  console.log(JSON.stringify({ handoff, review }, null, 2));
}
