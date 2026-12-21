// Both reports use blasto-browser. Identify each one by its position in the command.
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { requireThat } from "./context.mjs";

const labels = new Map([
  ["three", "Three items (three)"],
  ["empty", "Empty cart (empty)"],
  ["free", "Free items (free)"],
  ["four", "Four items (four)"],
]);
const unavailable = "Cannot compare carts. Check both reports and the local Blasto release build.";

export function compareCart(folders) {
  requireThat(folders.length === 2 && folders.every(path => path.trim() && !path.startsWith("--")),
    "Usage: node ai/explain.mjs --compare-cart FIRST_DIR SECOND_DIR");

  // Spec checks the two files with both checkers before comparing totals by ID.
  // Keep its diagnostics private. Only use a complete comparison from this checkout.
  const checker = fileURLToPath(new URL("../spec/check-website.mjs", import.meta.url));
  const run = spawnSync(process.execPath, [checker, "--compare-cart", ...folders], {
    env: {}, encoding: "utf8", timeout: 12000,
  });
  requireThat(!run.error && !run.stderr && [0, 4].includes(run.status), unavailable);
  let summary;
  try {
    summary = JSON.parse(run.stdout);
  } catch {
    throw Error(unavailable);
  }
  const { state, offline: first, browser: second, different } = summary ?? {};
  for (const report of [first, second]) {
    requireThat(report?.file === "valid" && report.skipped?.length === 0 &&
      Array.isArray(report.passed) && Array.isArray(report.failed) &&
      report.report === (report.failed.length ? "mismatch" : "examples-match") &&
      report.passed.length + report.failed.length === labels.size &&
      [...labels.keys()].every(id => report.passed.includes(id) || report.failed.includes(id)), unavailable);
  }
  requireThat(Array.isArray(different) && different.every(id => first.failed.includes(id) ||
    second.failed.includes(id)), unavailable);

  const observations = [];
  for (const [id, label] of labels) {
    const left = first.failed.includes(id);
    const right = second.failed.includes(id);
    if (!left && !right) continue;
    let reason;
    if (left && right) {
      reason = different.includes(id) ? "Both reports show different wrong totals."
        : "Both reports show the same wrong total.";
    } else {
      requireThat(different.includes(id), unavailable);
      reason = left ? "The first report fails. The second matches."
        : "The first report matches. The second fails.";
    }
    observations.push(label + " · " + reason);
  }
  requireThat(state === (observations.length ? "mismatch" : "examples-match") &&
    run.status === (observations.length ? 4 : 0), unavailable);
  if (!observations.length) observations.push("Both reports match all four cart examples.");
  return { state, observations };
}
