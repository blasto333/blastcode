// node ai/job_029.mjs · Offline replay of two synthetic catalog runs.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { isDeepStrictEqual as same } from "node:util";
import { requireThat } from "./context.mjs";

const root = new URL("../", import.meta.url);
const catalog = "spec/catalog.blastospec";
const invalid = "Check the saved catalog examples and replies.";

function replay(status, ...args) {
  // The existing JSON readers use the source token for unsigned integers.
  const flags = process.versions.node.startsWith("20.") ? ["--harmony-json-parse-with-source"] : [];
  const result = spawnSync(process.execPath, [...flags, ...args], {
    cwd: root, encoding: "utf8", env: {}, timeout: 5000,
  });
  requireThat(result.status === status, invalid);
  return JSON.parse(result.stdout);
}

// A failed run contributes no results, even if earlier lookups succeeded.
function checkArgs(run) {
  if (run.status !== 0) return [catalog];
  return [catalog, "--results", run.report, "--target", "python"];
}

function ownerSummary(item, run, check) {
  if (run.status !== 0) {
    requireThat(check.report === "skipped" && same(check.passed, []) && same(check.failed, []) &&
      check.skipped.length === 3 && check.skipped.includes("item-" + item), invalid);
    return { item, completed: false,
      summary: "Catalog lookup failed. Check skipped. The shop owner still decides what shoppers see." };
  }

  requireThat(check.report === "examples-match", invalid);
  const row = run.results.find(row => row.inputs.item === item);
  requireThat(row && row.id === "item-" + item && check.passed.includes(row.id), invalid);
  if (item === 3 && same(row.actual, { missing: true })) {
    return { item, completed: true, summary: "Lookup succeeded. No known price for this item." };
  }
  requireThat(item === 2 && row.actual === 0, invalid);
  return { item, completed: true, summary: "Lookup succeeded. This item is free (0 cents)." };
}

function summaries() {
  // Synthetic runner outcomes. The same item can fail in one run and
  // return an explicit missing marker in another.
  const outage = { status: 1, item: 3 };
  const saved = { status: 0, report: "spec/catalog-results.json" };
  const group = replay(2, "spec/check.mjs", ...checkArgs(outage), "--also", ...checkArgs(saved));
  requireThat(group.state === "partial", invalid);
  const [stopped, measured] = group.checks;

  // A suggestion about the covered item cannot supply an answer or settle
  // what shoppers should see during an outage.
  const questions = replay(0, "ai/propose.mjs", "ai/catalog-context.json",
    "--review", "ai/catalog-review.json", "ai/catalog-reply.json");
  requireThat(same(questions, []), invalid);

  const { results } = JSON.parse(readFileSync(new URL(saved.report, root), "utf8"));
  const checked = { ...saved, results };
  return [
    ownerSummary(outage.item, outage, stopped),
    ownerSummary(3, checked, measured),
    ownerSummary(2, checked, measured),
  ];
}

try {
  console.log(JSON.stringify(summaries(), null, 2));
} catch {
  console.error(invalid);
  process.exitCode = 1;
}
