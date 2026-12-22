// The labels and explanations come from this checkout, never from a report.
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { requireThat } from "./context.mjs";

const cart = {
  flag: "--compare-cart",
  labels: new Map([
    ["three", "Three items (three)"],
    ["empty", "Empty cart (empty)"],
    ["free", "Free items (free)"],
    ["four", "Four items (four)"],
  ]),
  same: "Both reports show the same wrong total.",
  different: "Both reports show different wrong totals.",
  // Both carts use blasto-browser. Identify them by their position in the command.
  firstOnly: "The first report fails. The second matches.",
  secondOnly: "The first report matches. The second fails.",
  match: "Both reports match all four cart examples.",
  unavailable: "Cannot compare carts. Check both reports and the local Blasto release build.",
};

const tour = {
  flag: "--compare-tour",
  labels: new Map([
    ["one-guide", "One guide (one-guide)"],
    ["two-guides", "Two guides (two-guides)"],
    ["guests-only", "Guests only (guests-only)"],
  ]),
  same: "Native and WASI show the same wrong seat count.",
  different: "Native and WASI show different wrong seat counts.",
  firstOnly: "Native fails. WASI matches.",
  secondOnly: "Native matches. WASI fails.",
  match: "Native and WASI match all three tour examples.",
  unavailable: "Cannot compare tour builds. Check both reports and the local Blasto release build.",
};

export function compareCart(folders) {
  requireThat(folders.length === 2 && folders.every(path => path.trim() && !path.startsWith("--")),
    "Usage: node ai/explain.mjs --compare-cart FIRST_DIR SECOND_DIR");
  return compare(cart, folders);
}

export function compareTour(folders) {
  requireThat(folders.length === 1 && folders[0].trim() && !folders[0].startsWith("--"),
    "Usage: node ai/explain.mjs --compare-tour DIR");
  return compare(tour, folders);
}

const build = {
  flag: "--check-build",
  label: "Test build",
  operation: "website.steakhouse.test-build.v1",
  failures: new Map([
    ["suggested", "Failed (suggested) · The example allowed a test build on a suggestion alone."],
    ["disconnected", "Failed (disconnected) · The example allowed a test build without a connection."],
    ["pending", "Failed (pending) · The example allowed a test build before the owner approved it."],
    ["approved", "Failed (approved) · The example blocked an approved test build with a connected account."],
  ]),
  match: "The report matches all four restaurant test build examples.",
  skipped: "Skipped all four test build examples. Check the report and target.",
  owner: "Only the owner can approve a real build.",
  unavailable: "Restaurant test build unchecked. Check the report, target and local Blasto release build.",
};

const reserve = {
  flag: "--check-reserve",
  label: "Reserve",
  operation: "website.steakhouse.reserve.v1",
  failures: new Map([
    ["missing", "Failed (missing) · The example showed Reserve without a link."],
    ["removed", "Failed (removed) · The example showed Reserve after the link was removed."],
    ["unchecked", "Failed (unchecked) · The example showed Reserve before the owner verified the link."],
    ["ready", "Failed (ready) · The example hid Reserve despite a verified link."],
  ]),
  match: "The report matches all four Reserve examples.",
  skipped: "Skipped all four Reserve examples. Check the report and target.",
  owner: "The owner must verify that the link opens the right restaurant on OpenTable.",
  unavailable: "Reserve examples skipped. Check the report, target and local Blasto release build.",
};

const confirmations = {
  flag: "--check-confirmations",
  label: "Confirmations",
  operation: "website.steakhouse.confirmations.v1",
  failures: new Map([
    ["none", "Failed (none) · The example confirmed a table without a request."],
    ["one", "Failed (one) · The only request for the last table got no confirmation."],
    ["two", "Failed (two) · Neither request for the last table got a confirmation."],
  ]),
  match: "The report matches all three examples for the last table.",
  skipped: "Skipped all three confirmation examples. Check the report and target.",
  owner: "The restaurant decides who gets the table.",
  unavailable: "Table confirmations skipped. Check the report, target and local Blasto release build.",
};

export function checkRestaurant(args) {
  return checkRestaurantReports({
    flag: "--check-restaurant",
    rules: [reserve, build, confirmations],
    unavailable: "Cannot check the restaurant. Check the reports folder, target and local Blasto release build.",
  }, args);
}

export function checkConfirmations(args) {
  return checkRestaurantReports(confirmations, args);
}

export function checkBuild(args) {
  return checkRestaurantReports(build, args);
}

export function checkReserve(args) {
  return checkRestaurantReports(reserve, args);
}

const restaurantTargets = new Map([["blasto-native", "Native"], ["blasto-wasi", "WASI"]]);

function checkRestaurantReports(command, args) {
  const { rules = [command], unavailable } = command;
  const [folder, flag, target] = args;
  const both = target === "both";
  const grouped = rules.length > 1;
  requireThat(args.length === 3 && folder.trim() && !folder.startsWith("--") && flag === "--target" &&
    (both || restaurantTargets.has(target)),
    "Usage: node ai/explain.mjs " + command.flag + " DIR --target blasto-native|blasto-wasi|both");
  // Read one agreed summary. Cart and greeting results don't affect the restaurant's exit code.
  const { summary, status } = checkWebsite(["--reports", folder, "--restaurant", target], unavailable);
  requireThat(summary?.version === 1 && Array.isArray(summary.checks) &&
    summary.state === ({ 0: "examples-match", 1: "invalid", 4: "mismatch" })[status], unavailable);
  const targets = both ? [...restaurantTargets.keys()] : [target];

  const observations = [];
  let state = "examples-match";
  for (const rule of rules) {
    const matches = summary.checks.filter(item => item?.operation === rule.operation);
    requireThat(matches.length === targets.length, unavailable);
    for (const selected of targets) {
      const report = matches.find(item => item.target === selected);
      requireThat(report?.revision === 1, unavailable);
      let prefix = both || grouped ? restaurantTargets.get(selected) + " · " : "";
      if (grouped) prefix += rule.label + " · ";
      // A single report keeps its original error. In a group, show the other results too.
      if ((both || grouped) && report.report === "invalid") {
        requireSkipped(report, rule.failures, status, unavailable);
        observations.push(prefix + rule.skipped);
        state = "invalid";
        continue;
      }
      requireComplete(report, rule.failures, unavailable);
      if (!report.failed.length) observations.push(prefix + rule.match);
      for (const [id, message] of rule.failures) {
        if (report.failed.includes(id)) observations.push(prefix + message);
      }
      if (report.failed.length && state !== "invalid") state = "mismatch";
    }
    observations.push(rule.owner);
  }
  return { state, observations };
}

// Both Spec checkers must agree. Keep their diagnostics private.
function checkWebsite(args, unavailable) {
  const checker = fileURLToPath(new URL("../spec/check-website.mjs", import.meta.url));
  const run = spawnSync(process.execPath, [checker, ...args], {
    env: {}, encoding: "utf8", timeout: 12000,
  });
  requireThat(!run.error && !run.stderr && [0, 1, 4].includes(run.status), unavailable);
  try {
    return { summary: JSON.parse(run.stdout), status: run.status };
  } catch {
    throw Error(unavailable);
  }
}

function requireSkipped(report, labels, status, unavailable) {
  requireThat(status === 1 && report.file === "valid" &&
    Array.isArray(report.passed) && !report.passed.length && Array.isArray(report.failed) && !report.failed.length &&
    Array.isArray(report.skipped) && report.skipped.length === labels.size &&
    [...labels.keys()].every(id => report.skipped.includes(id)), unavailable);
}

function requireComplete(report, labels, unavailable) {
  requireThat(report?.file === "valid" && Array.isArray(report.skipped) && report.skipped.length === 0 &&
    Array.isArray(report.passed) && Array.isArray(report.failed) &&
    report.report === (report.failed.length ? "mismatch" : "examples-match") &&
    report.passed.length + report.failed.length === labels.size &&
    [...labels.keys()].every(id => report.passed.includes(id) || report.failed.includes(id)), unavailable);
}

function compare(rule, folders) {
  const { flag, labels, unavailable } = rule;
  const { summary, status } = checkWebsite([flag, ...folders], unavailable);
  requireThat([0, 4].includes(status), unavailable);
  const { state, offline, browser, native, wasi, different, sameFailure } = summary ?? {};
  const [first, second] = rule === tour ? [native, wasi] : [offline, browser];
  for (const report of [first, second]) requireComplete(report, labels, unavailable);
  const validIds = ids => Array.isArray(ids) && new Set(ids).size === ids.length && ids.every(id => labels.has(id));
  requireThat(validIds(different), unavailable);
  if (rule === tour) {
    requireThat(native.target === "blasto-native" && wasi.target === "blasto-wasi" && validIds(sameFailure), unavailable);
  }

  const observations = [];
  for (const [id, label] of labels) {
    const left = first.failed.includes(id);
    const right = second.failed.includes(id);
    const differs = different.includes(id);
    // A difference may mean either one wrong answer or two different wrong answers.
    if (rule === tour) requireThat(sameFailure.includes(id) === (left && right && !differs), unavailable);
    if (!left && !right) {
      requireThat(!differs, unavailable);
      continue;
    }
    let reason;
    if (left && right) {
      reason = differs ? rule.different : rule.same;
    } else {
      requireThat(differs, unavailable);
      reason = left ? rule.firstOnly : rule.secondOnly;
    }
    observations.push(label + " · " + reason);
  }
  requireThat(state === (observations.length ? "mismatch" : "examples-match") &&
    status === (observations.length ? 4 : 0), unavailable);
  if (!observations.length) observations.push(rule.match);
  return { state, observations };
}
