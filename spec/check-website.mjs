// The operator supplies report paths. Neither draft nor report selects a program,
// another file or a target. Keep per-report diagnostics out of the summary.
import { spawnSync } from "node:child_process";
import { lstatSync } from "node:fs";
import { join, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { fileURLToPath, pathToFileURL } from "node:url";
import { readJson } from "./data.mjs";

const checker = process.env.BLASTO_SPEC_TEST_CLI
  ? resolve(process.env.BLASTO_SPEC_TEST_CLI)
  : fileURLToPath(new URL(process.platform === "win32"
    ? "../target/release/blasto.exe" : "../target/release/blasto", import.meta.url));
const cart = { name: "cart", operation: "website.cart.total.v1", target: "blasto-browser", examples: 4 };
const tour = { name: "tour", operation: "website.tour.seats.v1", examples: 3 };
const builds = ["blasto-native", "blasto-wasi"];
const rules = [
  cart,
  { name: "greeting", operation: "website.greeting.status.v1", target: "blasto-worker" },
];

function spec(name) {
  return fileURLToPath(new URL("./website/" + name + ".blastospec", import.meta.url));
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
    "       node spec/check-website.mjs --reports DIR [--restaurant blasto-native|blasto-wasi|both]\n" +
    "       node spec/check-website.mjs --reports DIR --tour blasto-native|blasto-wasi|both\n" +
    "       node spec/check-website.mjs --compare-tour DIR\n" +
    "       node spec/check-website.mjs --compare-cart OFFLINE_DIR BROWSER_DIR");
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
export function agreedSummary(native, reference, count = 5) {
  if (native.reply?.version !== 1 || native.reply.checks?.length !== count || !isDeepStrictEqual(native, reference)) {
    return invalid("The checkers disagree. Check each rule separately.");
  }
  return native;
}

function replay(args) {
  const [, path, flag, selected] = args;
  const withTarget = args.length === 4 && ["--restaurant", "--tour"].includes(flag) &&
    (builds.includes(selected) || selected === "both");
  if (!path?.trim() || path.startsWith("--") || (args.length !== 2 && !withTarget)) usage();
  const folder = resolve(path);
  try {
    if (!lstatSync(folder).isDirectory()) return invalid("Choose a reports folder instead of a file or link.");
  } catch {
    return invalid("Could not open the reports folder.");
  }

  // Pass missing requested paths through so both checkers can flag them.
  const inputs = [];
  function add(name, target, filename) {
    if (inputs.length) inputs.push("--also");
    inputs.push(spec(name));
    if (target) inputs.push("--results", join(folder, filename), "--target", target);
  }
  for (const { name, target } of rules) add(name, target, name + "-results.json");
  const targets = selected === "both" ? builds : [selected];
  if (flag === "--tour") {
    for (const target of targets) add("tour", target, "tour-" + target + ".blastospec");
    return checkBoth(inputs, rules.length + targets.length);
  }

  // The default still lists the three restaurant rules as skipped.
  for (const target of targets) {
    add("growth-reserve", target, target + "-reserve.json");
    add("growth-build", target, target + "-build.json");
    add("steakhouse", target, target + ".json");
  }
  return checkBoth(inputs, rules.length + 3 * targets.length);
}

export function runCheckers(inputs) {
  const native = check(...inputs);
  const reference = run(process.execPath, [fileURLToPath(new URL("./check.mjs", import.meta.url)), ...inputs]);
  return [native, reference];
}

function checkBoth(inputs, count) {
  try {
    return agreedSummary(...runCheckers(inputs), count);
  } catch {
    return invalid("Could not run both checkers. Check the local Blasto build and Node version.");
  }
}

// The comparison reads both files again for differences. Reject aliases and
// changes during replay. As with --reports, keep the parent directories trusted.
function reportFile({ folder, filename, target }) {
  if (!lstatSync(folder).isDirectory()) throw new Error("Expected a reports folder.");
  const file = join(folder, filename);
  const info = lstatSync(file, { bigint: true, throwIfNoEntry: false });
  // Let both checkers mark a missing report invalid and keep the other result.
  if (!info) return { file, target };
  if (!info.isFile() || info.nlink !== 1n) throw new Error("Expected a regular report.");
  const { dev, ino, size, mtimeNs, ctimeNs } = info;
  return { file, target, dev, ino, size, mtimeNs, ctimeNs };
}

function compare([flag, ...paths]) {
  const seats = flag === "--compare-tour";
  if (paths.length !== (seats ? 1 : 2) || paths.some(path => !path.trim() || path.startsWith("--"))) usage();
  const folders = paths.map(path => resolve(path));
  const rule = seats ? tour : cart;
  const reports = seats
    ? builds.map(target => ({ target, folder: folders[0], filename: "tour-" + target + ".blastospec" }))
    : folders.map(folder => ({ target: cart.target, folder, filename: "cart-results.json" }));
  const files = () => reports.map(reportFile);
  try {
    const [a, b] = files();
    if (a.file === b.file || (a.ino !== undefined && a.dev === b.dev && a.ino === b.ino)) {
      return invalid("Choose two separate " + rule.name + " reports.");
    }

    // Check each measurement against the draft so a shared mistake still fails.
    const inputs = ({ file, target }) => [spec(rule.name), "--results", file, "--target", target];
    const { code, reply } = checkBoth([...inputs(a), "--also", ...inputs(b)], 2);
    if (!reply.checks) return { code, reply };
    if (reply.checks.some((item, i) => item.operation !== rule.operation || item.revision !== 1 ||
        item.target !== reports[i].target ||
        item.passed.length + item.failed.length + item.skipped.length !== rule.examples)) {
      return invalid(seats ? "Expected the three examples from the revision 1 website tour draft."
        : "Expected the four examples from the revision 1 website cart draft.");
    }
    const [first, second] = reply.checks;
    const summary = seats ? { state: reply.state, native: first, wasi: second }
      : { state: reply.state, offline: first, browser: second };
    if (code === 0 || code === 4) {
      const totals = ({ file }) => new Map(readJson(file).results.map(row => [row.id, row.actual]));
      const left = totals(a);
      const right = totals(b);
      summary.different = [...first.passed, ...first.failed].filter(id => left.get(id) !== right.get(id)).sort();
      if (seats) {
        summary.sameFailure = first.failed.filter(id => second.failed.includes(id) && left.get(id) === right.get(id));
      }
    }
    if (!isDeepStrictEqual([a, b], files())) return invalid("The " + rule.name + " reports changed during replay.");
    return { code, reply: summary };
  } catch {
    return invalid(seats ? "Choose a folder with two regular tour reports."
      : "Choose two separate folders with regular cart reports.");
  }
}

if (import.meta.main ?? (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href)) {
  const args = process.argv.slice(2);
  const { code, reply } = ["--compare-cart", "--compare-tour"].includes(args[0]) ? compare(args)
    : args[0] === "--reports" ? replay(args) : separate(args);
  console.log(JSON.stringify(reply, null, 2));
  process.exitCode = code;
}
