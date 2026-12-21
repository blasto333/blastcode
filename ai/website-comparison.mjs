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

function compare(rule, folders) {
  const { flag, labels, unavailable } = rule;
  // Spec checks the files with both checkers before comparing totals by ID.
  // Keep its diagnostics private. Only use a complete comparison from this checkout.
  const checker = fileURLToPath(new URL("../spec/check-website.mjs", import.meta.url));
  const run = spawnSync(process.execPath, [checker, flag, ...folders], {
    env: {}, encoding: "utf8", timeout: 12000,
  });
  requireThat(!run.error && !run.stderr && [0, 4].includes(run.status), unavailable);
  let summary;
  try {
    summary = JSON.parse(run.stdout);
  } catch {
    throw Error(unavailable);
  }
  const { state, offline, browser, native, wasi, different, sameFailure } = summary ?? {};
  const [first, second] = rule === tour ? [native, wasi] : [offline, browser];
  for (const report of [first, second]) {
    requireThat(report?.file === "valid" && Array.isArray(report.skipped) && report.skipped.length === 0 &&
      Array.isArray(report.passed) && Array.isArray(report.failed) &&
      report.report === (report.failed.length ? "mismatch" : "examples-match") &&
      report.passed.length + report.failed.length === labels.size &&
      [...labels.keys()].every(id => report.passed.includes(id) || report.failed.includes(id)), unavailable);
  }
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
    run.status === (observations.length ? 4 : 0), unavailable);
  if (!observations.length) observations.push(rule.match);
  return { state, observations };
}
