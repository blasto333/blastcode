// The labels and explanations come from this checkout, never from a report.
import { spawnSync } from "node:child_process";
import { lstatSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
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

const websiteRules = [
  {
    label: "Browser cart",
    filename: "cart-results.json",
    operation: "website.cart.total.v1",
    target: "blasto-browser",
    failures: new Map([
      ["three", "The total for three items was wrong."],
      ["empty", "The cart charged for an empty order."],
      ["free", "The cart charged for free items."],
      ["four", "The total for four items was wrong."],
    ]),
    match: "All four totals match.",
    skipped: "Skipped (three, empty, free, four) · Check the report and cart inputs.",
  },
  {
    label: "Worker greeting",
    filename: "greeting-results.json",
    operation: "website.greeting.status.v1",
    target: "blasto-worker",
    failures: new Map([
      ["visit", "A normal visit should return HTTP 200."],
      ["override", "A request to set the hour should return HTTP 400."],
      ["post", "A POST request should return HTTP 405."],
      ["head", "A HEAD request should return HTTP 405."],
    ]),
    match: "All four responses match.",
    skipped: "Skipped (visit, override, post, head) · Check the report and request numbers.",
  },
];

// Check both sets independently. A skipped greeting says nothing about a fix or a regression.
export function checkWebsiteFolders(folders) {
  requireThat(folders.length === 2 && folders.every(path => path.trim() && !path.startsWith("--")),
    "Usage: node ai/explain.mjs --check-website FIRST_DIR SECOND_DIR");
  const unavailable = "Cannot check the cart and greeting. Check both folders and the local Blasto release build.";
  const { reports } = checkedFolders(folders, websiteRules.map(rule => rule.filename), unavailable);
  const observations = [];
  let state = "examples-match";
  for (const [side, get] of reports.entries()) {
    const label = side === 0 ? "First" : "Second";
    for (const rule of websiteRules) {
      const report = get(rule);
      if (report.report === "invalid") state = "invalid";
      else if (report.failed.length && state !== "invalid") state = "mismatch";
      observations.push(...describeReport(rule, report, label + " · " + rule.label + " · "));
    }
  }
  return { state, observations };
}

export function compareWebsite(folders) {
  requireThat(folders.length === 2 && folders.every(path => path.trim() && !path.startsWith("--")),
    "Usage: node ai/explain.mjs --compare-website FIRST_DIR SECOND_DIR");
  return compareFolders(folders, websiteRules,
    "Cannot compare the cart and greeting. Check both folders and the local Blasto release build.");
}

const build = {
  flag: "--check-build",
  suffix: "-build.json",
  label: "Test build",
  operation: "website.steakhouse.test-build.v1",
  failures: new Map([
    ["suggested", "The example allowed a test build on a suggestion alone."],
    ["disconnected", "The example allowed a test build without a connection."],
    ["pending", "The example allowed a test build before the owner approved it."],
    ["approved", "The example blocked an approved test build with a connected account."],
  ]),
  match: "The report matches all four restaurant test build examples.",
  skipped: "Skipped all four test build examples. Check the report and target.",
  owner: "Only the owner can approve a real build.",
  unavailable: "Restaurant test build unchecked. Check the report, target and local Blasto release build.",
};

const reserve = {
  flag: "--check-reserve",
  suffix: "-reserve.json",
  label: "Reserve",
  operation: "website.steakhouse.reserve.v1",
  failures: new Map([
    ["missing", "The example showed Reserve without a link."],
    ["removed", "The example showed Reserve after the link was removed."],
    ["unchecked", "The example showed Reserve before the owner verified the link."],
    ["ready", "The example hid Reserve despite a verified link."],
  ]),
  match: "The report matches all four Reserve examples.",
  skipped: "Skipped all four Reserve examples. Check the report and target.",
  owner: "The owner must verify that the link opens the right restaurant on OpenTable.",
  unavailable: "Reserve examples skipped. Check the report, target and local Blasto release build.",
};

const confirmations = {
  flag: "--check-confirmations",
  suffix: ".json",
  label: "Confirmations",
  operation: "website.steakhouse.confirmations.v1",
  failures: new Map([
    ["none", "The example confirmed a table without a request."],
    ["one", "The only request for the last table got no confirmation."],
    ["two", "Neither request for the last table got a confirmation."],
  ]),
  match: "The report matches all three examples for the last table.",
  skipped: "Skipped all three confirmation examples. Check the report and target.",
  owner: "The restaurant decides who gets the table.",
  unavailable: "Table confirmations skipped. Check the report, target and local Blasto release build.",
};

const restaurantRules = [reserve, build, confirmations];

export function checkRestaurant(args) {
  return checkRestaurantReports({
    flag: "--check-restaurant",
    rules: restaurantRules,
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
  const targets = both ? [...restaurantTargets.keys()] : [target];
  const reports = folderReports(folder, unavailable, target);
  const observations = [];
  let state = "examples-match";
  for (const rule of rules) {
    for (const selected of targets) {
      const report = reports(rule, selected);
      let prefix = both || grouped ? restaurantTargets.get(selected) + " · " : "";
      if (grouped) prefix += rule.label + " · ";
      // A single report keeps its original error. In a group, show the other results too.
      if (report.report === "invalid") {
        requireThat(both || grouped, unavailable);
        state = "invalid";
      } else if (report.failed.length && state !== "invalid") {
        state = "mismatch";
      }
      observations.push(...describeReport(rule, report, prefix));
    }
    observations.push(rule.owner);
  }
  return { state, observations };
}

// Without --restaurant, Spec leaves the restaurant examples skipped (partial on success).
function folderReports(folder, unavailable, restaurant) {
  const args = ["--reports", folder];
  if (restaurant) args.push("--restaurant", restaurant);
  const { summary, status } = checkWebsite(args, unavailable);
  requireThat(summary?.version === 1 && Array.isArray(summary.checks) &&
    summary.state === ({ 0: "examples-match", 1: "invalid", 2: "partial", 4: "mismatch" })[status], unavailable);
  return (rule, selected = rule.target ?? restaurant) => {
    const matches = summary.checks.filter(item => item?.operation === rule.operation);
    requireThat(matches.length === (restaurant === "both" ? restaurantTargets.size : 1), unavailable);
    const report = matches.find(item => item.target === selected);
    requireThat(report?.revision === 1, unavailable);
    if (report.report === "invalid") requireSkipped(report, rule.failures, status, unavailable);
    else requireComplete(report, rule.failures, unavailable);
    return report;
  };
}

function describeReport(rule, report, prefix) {
  if (report.report === "invalid") return [prefix + rule.skipped];
  if (!report.failed.length) return [prefix + rule.match];
  const lines = [];
  for (const [id, message] of rule.failures) {
    if (report.failed.includes(id)) lines.push(prefix + "Failed (" + id + ") · " + message);
  }
  return lines;
}

// Spec treats absent and malformed reports alike. Check only file metadata to
// distinguish them, reject aliases and catch changes between folder checks.
function reportFiles(folders, filenames, unavailable) {
  try {
    const seen = new Set();
    function remember({ dev, ino }) {
      const key = dev + "/" + ino;
      requireThat(!seen.has(key), unavailable);
      seen.add(key);
      return key;
    }
    return folders.map(folder => {
      const dir = lstatSync(folder, { bigint: true });
      requireThat(dir.isDirectory(), unavailable);
      const key = remember(dir);
      const reports = filenames.map(filename => {
        const info = lstatSync(join(folder, filename), { bigint: true, throwIfNoEntry: false });
        if (!info) return null;
        requireThat(info.isFile() && info.nlink === 1n, unavailable);
        // A single file can be mounted at another path without a second hard link.
        remember(info);
        const { dev, ino, size, mtimeNs, ctimeNs } = info;
        return { dev, ino, size, mtimeNs, ctimeNs };
      });
      return { key, reports };
    });
  } catch {
    throw Error(unavailable);
  }
}

function checkedFolders(paths, filenames, unavailable, restaurant) {
  const folders = paths.map(path => resolve(path));
  const files = reportFiles(folders, filenames, unavailable);
  const reports = folders.map(folder => folderReports(folder, unavailable, restaurant));
  requireThat(isDeepStrictEqual(files, reportFiles(folders, filenames, unavailable)), unavailable);
  return { files, reports };
}

export function compareRestaurant(args) {
  const [first, second, flag, target] = args;
  requireThat(args.length === 4 && [first, second].every(path => path.trim() && !path.startsWith("--")) &&
    flag === "--target" && restaurantTargets.has(target),
    "Usage: node ai/explain.mjs --compare-restaurant FIRST_DIR SECOND_DIR --target blasto-native|blasto-wasi");
  return compareFolders([first, second], restaurantRules,
    "Cannot compare the restaurant. Check both folders, target and local Blasto release build.", target);
}

function compareFolders(folders, rules, unavailable, restaurant) {
  const names = rules.map(rule => rule.filename ?? restaurant + rule.suffix);
  const { files, reports } = checkedFolders(folders, names, unavailable, restaurant);
  const targetLabel = restaurant ? restaurantTargets.get(restaurant) + " · " : "";
  const observations = [];
  let state = "examples-match";
  for (const [i, rule] of rules.entries()) {
    const prefix = targetLabel + rule.label + " · ";
    const pair = reports.map(get => get(rule));
    if (pair.some(report => report.report === "invalid")) {
      state = "invalid";
      // With no comparable result, keep the other report visible on its own.
      for (const [side, report] of pair.entries()) {
        const label = side === 0 ? "First report" : "Second report";
        const missing = !files[side].reports[i];
        requireThat(!missing || report.report === "invalid", unavailable);
        const reason = missing ? " missing" : report.report === "invalid" ? " invalid" : "";
        observations.push(...describeReport(rule, report, prefix + label + reason + " · "));
      }
    } else {
      const [before, after] = pair.map(report => report.failed);
      if (after.length && state !== "invalid") state = "mismatch";
      if (!before.length && !after.length) observations.push(prefix + "Both reports match the examples.");
      for (const [id, message] of rule.failures) {
        const wasWrong = before.includes(id);
        const nowWrong = after.includes(id);
        if (!wasWrong && !nowWrong) continue;
        const change = !wasWrong ? "New failure" : nowWrong ? "Still failing" : "Corrected";
        const history = nowWrong ? "" : "Only the first report failed. ";
        observations.push(prefix + change + " (" + id + ") · " + history + message);
      }
    }
    if (rule.owner) observations.push(rule.owner);
  }
  return { state, observations };
}

// Both Spec checkers must agree. Keep their diagnostics private.
function checkWebsite(args, unavailable) {
  const checker = fileURLToPath(new URL("../spec/check-website.mjs", import.meta.url));
  const run = spawnSync(process.execPath, [checker, ...args], {
    env: {}, encoding: "utf8", timeout: 12000,
  });
  const partial = args[0] === "--reports" && args.length === 2 && run.status === 2;
  requireThat(!run.error && !run.stderr && (partial || [0, 1, 4].includes(run.status)), unavailable);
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
