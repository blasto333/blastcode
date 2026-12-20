import { isDeepStrictEqual } from "node:util";
import { checkId, checkInputs, exact, operations, requireThat } from "./context.mjs";

const header = ["version", "operation", "revision"];

function match(context, row, fields) {
  exact(row, [...header, ...fields]);
  requireThat(header.every(key => row[key] === context[key]),
    "Check the operation and revision against the reviewed context.");
}

export function draft(context, reply) {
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
export function review(context, local, replies) {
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
