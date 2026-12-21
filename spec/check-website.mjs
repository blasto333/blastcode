// The operator supplies report paths. Neither draft nor report selects a program,
// another file or a target. Only the trusted native checker reads their contents.
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const checker = process.env.BLASTO_SPEC_TEST_CLI
  ? resolve(process.env.BLASTO_SPEC_TEST_CLI)
  : fileURLToPath(new URL(process.platform === "win32"
    ? "../target/release/blasto.exe" : "../target/release/blasto", import.meta.url));
const rules = [
  { name: "cart", operation: "website.cart.total.v1", target: "blasto-browser" },
  { name: "greeting", operation: "website.greeting.status.v1", target: "blasto-worker" },
];

function check(file, ...args) {
  const run = spawnSync(checker, ["spec", "check", file, ...args],
    { encoding: "utf8", timeout: 5000 });
  if (run.error || run.signal) throw new Error("Could not run the checker.");
  return { code: run.status, reply: JSON.parse(run.stdout) };
}

function inspect({ name, operation, target }, report) {
  const file = fileURLToPath(new URL("../website/spec/" + name + ".json", import.meta.url));
  const item = { target, file: "invalid", report: "skipped", passed: [], failed: [], skipped: [] };
  try {
    // The plan gives us every ID, even when there is no report to compare.
    const plan = check(file, "--plan");
    if (plan.code === 1 && plan.reply.state === "invalid") {
      // Individual checks can include invalid IDs or stale inputs in diagnostics.
      item.message = "Check this spec separately. Use a single-call spec (versions 1–3).";
      return item;
    }
    if (plan.code !== 0) throw new Error("Unexpected checker result.");
    if (plan.reply.operation !== operation || plan.reply.version !== 2) {
      item.message = "Expected the version 2 website plan for " + operation + ".";
      return item;
    }
    const ids = plan.reply.cases.map(row => row.id);
    item.file = "valid";
    item.skipped = ids;
    if (!report) return item;

    const { code, reply } = check(file, "--results", report, "--target", target);
    if (code === 1 && reply.state === "invalid") {
      item.report = "invalid";
      item.message = "Check this report separately with --results and --target.";
      return item;
    }
    if (code === 0 && reply.state === "examples-match" && reply.target === target &&
        reply.examples === ids.length) {
      item.passed = ids;
    } else if (code === 4 && reply.state === "mismatch" && reply.target === target &&
               reply.failed.length && reply.failed.every(id => ids.includes(id))) {
      item.failed = reply.failed;
      item.passed = ids.filter(id => !item.failed.includes(id));
    } else {
      throw new Error("Unexpected checker result.");
    }
    item.report = reply.state;
    item.skipped = [];
  } catch {
    if (item.file === "valid") item.report = "checker-error";
    else item.file = "checker-error";
    item.message = "Check the local Blasto build and try again.";
  }
  return item;
}

const reports = new Map();
const args = process.argv.slice(2);
for (let i = 0; i < args.length; i += 2) {
  const rule = rules.find(({ name }) => args[i] === "--" + name);
  const path = args[i + 1];
  if (!rule || reports.has(rule.name) || !path || path.startsWith("--")) {
    console.error("Usage: node spec/check-website.mjs [--cart REPORT] [--greeting REPORT]");
    process.exit(1);
  }
  reports.set(rule.name, resolve(path));
}

const results = Object.fromEntries(rules.map(rule => [rule.name, inspect(rule, reports.get(rule.name))]));
console.log(JSON.stringify(results, null, 2));
const items = Object.values(results);
if (items.some(item => item.file !== "valid" || ["invalid", "checker-error"].includes(item.report))) {
  process.exitCode = 1;
} else if (items.some(item => item.failed.length)) {
  process.exitCode = 4;
} else if (reports.size && reports.size < rules.length) {
  process.exitCode = 2;
}
