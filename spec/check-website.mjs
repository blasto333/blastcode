// The operator supplies report paths. Neither draft nor report selects a program,
// another file or a target. Keep per-report diagnostics out of the summary.
import { spawnSync } from "node:child_process";
import { lstatSync } from "node:fs";
import { join, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { fileURLToPath, pathToFileURL } from "node:url";

const checker = process.env.BLASTO_SPEC_TEST_CLI
  ? resolve(process.env.BLASTO_SPEC_TEST_CLI)
  : fileURLToPath(new URL(process.platform === "win32"
    ? "../target/release/blasto.exe" : "../target/release/blasto", import.meta.url));
const rules = [
  { name: "cart", operation: "website.cart.total.v1", target: "blasto-browser" },
  { name: "greeting", operation: "website.greeting.status.v1", target: "blasto-worker" },
];

function spec(name) {
  return fileURLToPath(new URL("../website/spec/" + name + ".json", import.meta.url));
}

function run(command, args) {
  const result = spawnSync(command, args, { encoding: "utf8", timeout: 5000 });
  if (result.error || result.signal) throw new Error("Could not run the checker.");
  return { code: result.status, reply: JSON.parse(result.stdout) };
}

function check(...args) {
  return run(checker, ["spec", "check", ...args]);
}

function inspect({ name, operation, target }, report) {
  const file = spec(name);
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

function usage() {
  console.error("Usage: node spec/check-website.mjs [--cart REPORT] [--greeting REPORT]\n" +
    "       node spec/check-website.mjs --reports DIR [--restaurant blasto-native|blasto-wasi]");
  process.exit(1);
}

function separate(args) {
  const reports = new Map();
  for (let i = 0; i < args.length; i += 2) {
    const rule = rules.find(({ name }) => args[i] === "--" + name);
    const path = args[i + 1];
    if (!rule || reports.has(rule.name) || !path || path.startsWith("--")) usage();
    reports.set(rule.name, resolve(path));
  }
  const reply = Object.fromEntries(rules.map(rule => [rule.name, inspect(rule, reports.get(rule.name))]));
  const items = Object.values(reply);
  let code = 0;
  if (items.some(item => item.file !== "valid" || ["invalid", "checker-error"].includes(item.report))) {
    code = 1;
  } else if (items.some(item => item.failed.length)) {
    code = 4;
  } else if (reports.size && reports.size < rules.length) {
    code = 2;
  }
  return { code, reply };
}

function invalid(message) {
  return { code: 1, reply: { state: "invalid", message } };
}

// Compare the exit status as well as the complete parsed summary. Never print
// conflicting checks, diagnostics or partial output from a failed checker.
export function agreedSummary(native, reference) {
  if (native.reply?.version !== 1 || native.reply.checks?.length !== 5 || !isDeepStrictEqual(native, reference)) {
    return invalid("The checkers disagree. Check each rule separately.");
  }
  return native;
}

function replay(args) {
  const [, path, flag, restaurant] = args;
  const withRestaurant = args.length === 4 && flag === "--restaurant" &&
    ["blasto-native", "blasto-wasi"].includes(restaurant);
  if (!path?.trim() || path.startsWith("--") || (args.length !== 2 && !withRestaurant)) usage();
  const folder = resolve(path);
  try {
    if (!lstatSync(folder).isDirectory()) return invalid("Choose a reports folder instead of a file or link.");
  } catch {
    return invalid("Could not open the reports folder.");
  }

  // Pass missing requested paths through to both checkers. Only an omitted
  // --restaurant skips the three rules without requiring their reports.
  const inputs = [];
  function add(name, target, filename) {
    if (inputs.length) inputs.push("--also");
    inputs.push(spec(name));
    if (target) inputs.push("--results", join(folder, filename), "--target", target);
  }
  for (const { name, target } of rules) add(name, target, name + "-results.json");
  add("growth-reserve", restaurant, restaurant + "-reserve.json");
  add("growth-build", restaurant, restaurant + "-build.json");
  add("steakhouse", restaurant, restaurant + ".json");

  try {
    const native = check(...inputs);
    const reference = run(process.execPath, [fileURLToPath(new URL("./check.mjs", import.meta.url)), ...inputs]);
    return agreedSummary(native, reference);
  } catch {
    return invalid("Could not run both checkers. Check the local Blasto build and Node version.");
  }
}

if (import.meta.main ?? (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href)) {
  const args = process.argv.slice(2);
  const { code, reply } = args[0] === "--reports" ? replay(args) : separate(args);
  console.log(JSON.stringify(reply, null, 2));
  process.exitCode = code;
}
