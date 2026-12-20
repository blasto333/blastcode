// Local preview. A model can suggest inputs, never the expected result or instructions.
import { isDeepStrictEqual } from "node:util";
import { checkId, checkInputs, exact, operations, read, requireThat, validateContext } from "./context.mjs";

function prompt(context) {
  const signature = operations.get(context.operation);
  const { version, operation, revision } = context;
  const { purpose, inputs, output } = signature;
  return [
    "Suggest one boundary case.",
    "Return only a JSON object with version, operation, revision, scenario and inputs.",
    "Copy version, operation and revision. Use a short scenario ID matching ^[a-z][a-z0-9_-]{0,47}$.",
    "Use whole numbers for " + Object.keys(signature.inputs).join(" and ") + " within bounds. Omit answers and explanations.",
    JSON.stringify({ version, operation, revision, purpose, inputs, output }),
  ].join("\n");
}

const header = ["version", "operation", "revision"];

function match(context, row, fields) {
  exact(row, [...header, ...fields]);
  requireThat(header.every(key => row[key] === context[key]),
    "Check the operation and revision against the reviewed context.");
}

function draft(context, reply) {
  match(context, reply, ["scenario", "inputs"]);
  const { version, operation, revision, scenario } = reply;
  checkId(scenario);
  checkInputs(context, reply.inputs);
  const signature = operations.get(operation);
  const inputs = Object.fromEntries(Object.keys(signature.inputs).map(key => [key, reply.inputs[key]]));
  // The reviewed question template keeps advice about servers and free text out of the draft.
  const question = signature.ask(inputs);
  return { version, operation, revision, scenario, inputs, question };
}

// Only this local step sees case IDs, coverage and deferrals. An observed
// answer from the running application is never evidence of a decision.
function review(context, local, replies) {
  match(context, local, ["covered", "deferred"]);
  const { covered, deferred } = local;
  requireThat([covered, deferred].every(rows => Array.isArray(rows) && rows.length <= 64),
    "Use lists of at most 64 covered cases and 64 deferred inputs.");
  const ids = new Set();
  const seen = [];
  function remember(inputs) {
    checkInputs(context, inputs);
    requireThat(!seen.some(other => isDeepStrictEqual(other, inputs)), "Repeated inputs in local review.");
    seen.push(inputs);
  }
  for (const row of covered) {
    exact(row, ["id", "inputs"]);
    checkId(row.id);
    requireThat(!ids.has(row.id), "Repeated case ID in local review.");
    ids.add(row.id);
    remember(row.inputs);
  }
  deferred.forEach(remember);

  // Validate the entire batch before returning anything, even hidden cases.
  const { priority } = operations.get(context.operation);
  const proposed = new Map();
  let best;
  let score = 0;
  for (const reply of replies) {
    const candidate = draft(context, reply);
    const { scenario, inputs } = candidate;
    requireThat(!proposed.has(scenario) || isDeepStrictEqual(proposed.get(scenario), inputs),
      "One scenario ID refers to different inputs.");
    proposed.set(scenario, inputs);
    if (ids.has(scenario) || seen.some(other => isDeepStrictEqual(other, inputs))) continue;
    const rank = priority(inputs);
    if (rank > score || (rank && rank === score && scenario < best.scenario)) {
      best = candidate;
      score = rank;
    }
  }
  return best ? [best] : [];
}

try {
  const [path, mode, saved, ...extra] = process.argv.slice(2);
  requireThat(path && [path, saved, ...extra].every(p => p === undefined || (p && !p.startsWith("--"))) &&
    (mode === undefined || (mode === "--reply" && saved && !extra.length) ||
      (mode === "--review" && saved && extra.length >= 1 && extra.length <= 64)),
    "Usage: node ai/propose.mjs CONTEXT [--reply REPLY | --review LOCAL REPLY ...] (up to 64 replies)");
  const context = read(path);
  validateContext(context);
  if (!mode) console.log(prompt(context));
  else {
    const result = mode === "--review" ? review(context, read(saved), extra.map(file => read(file))) : draft(context, read(saved));
    console.log(JSON.stringify(result, null, 2));
  }
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
