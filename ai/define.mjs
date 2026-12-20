// Owner-only, offline. Never import proposals, app observations or model output.
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { checkId, checkInputs, exact, read, requireThat, validateContext } from "./context.mjs";

const fields = "Use the owner decision format. Leave out reports, questions and approvals.";
const specLimit = 64 * 1024;

function example(context, decision) {
  const room = context.operation === "room.seats.v1";
  const result = room ? "seatsLeft" : "totalCents";
  exact(decision, ["id", ...Object.keys(context.inputs), result], fields);
  const { id, [result]: expected, ...inputs } = decision;
  checkId(id);
  checkInputs(context, inputs);
  requireThat(Number.isSafeInteger(expected) && expected >= context.output.min && expected <= context.output.max,
    "Provide a whole number within the output limits for each decision.");
  const rule = room
    ? "After " + inputs.guests + (inputs.guests === 1 ? " arrival" : " arrivals") +
      ", show " + expected + (expected === 1 ? " seat left." : " seats left.")
    : "With " + inputs.pct + "% off an order of " + inputs.cents + (inputs.cents === 1 ? " cent" : " cents") + ", charge " +
      expected + (expected === 1 ? " cent." : " cents.");
  return { id, rule, inputs, expected };
}

// Spec owns baseline validation. Give its checker private snapshots of the
// exact objects used here. Never reread the owner's paths during validation.
function checkChange(base, candidate) {
  const dir = mkdtempSync(join(tmpdir(), "blasto-decision-"));
  try {
    const checker = fileURLToPath(new URL("../spec/check.mjs", import.meta.url));
    for (const [name, value] of [["base", base], ["candidate", candidate]]) {
      writeFileSync(join(dir, name), JSON.stringify(value), { flag: "wx", mode: 0o600 });
    }
    const check = spawnSync(process.execPath, [checker, "candidate", "--against", "base", "--plan"], {
      cwd: dir, timeout: 5000, encoding: "utf8", env: {},
    });
    requireThat(check.status === 3 && JSON.parse(check.stdout).state === "review-needed",
      "Check the baseline and additions with the local Spec checker. Use a checkout that includes spec/check.mjs.");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function define(context, owner, base) {
  validateContext(context);
  requireThat(context.version === 1, "Draft decisions only for the class or shop.");
  exact(owner, ["version", "operation", "baseRevision", "decisions"], fields);
  const { version, operation, baseRevision, decisions } = owner;
  requireThat(version === context.version && operation === context.operation &&
    baseRevision === (base === undefined ? 0 : context.revision) &&
    (base === undefined ? context.revision === 1 : context.revision < 4294967295),
    "Check the operation and base revision. Use zero only for a new specification.");
  requireThat(Array.isArray(decisions) && decisions.length > 0 && decisions.length <= 64,
    "Supply one to 64 owner decisions.");
  const examples = [];
  if (base !== undefined) {
    const { examples: original, ...brief } = base ?? {};
    requireThat(isDeepStrictEqual(brief, context) && Array.isArray(original) && original.length + decisions.length <= 64,
      "Use a matching baseline with room for the new decisions.");
    examples.push(...original);
  }
  for (const decision of decisions) {
    const entry = example(context, decision);
    requireThat(!examples.some(row => row?.id === entry.id || isDeepStrictEqual(row?.inputs, entry.inputs)),
      "Each decision needs a new ID and new inputs.");
    examples.push(entry);
  }
  const candidate = { ...context, revision: baseRevision + 1, examples };
  if (base !== undefined) checkChange(base, candidate);
  return candidate;
}

try {
  const [brief, decisions, mode, baseline, ...extra] = process.argv.slice(2);
  requireThat(brief && decisions && !extra.length && (mode === undefined || (mode === "--extend" && baseline)),
    "Usage: node ai/define.mjs CONTEXT DECISIONS [--extend BASE]");
  const candidate = define(read(brief), read(decisions), baseline ? read(baseline, specLimit) : undefined);
  const output = JSON.stringify(candidate, null, 2) + "\n";
  requireThat(Buffer.byteLength(output) <= specLimit, "The formatted draft exceeds the 64 KiB Spec limit.");
  process.stdout.write(output);
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
