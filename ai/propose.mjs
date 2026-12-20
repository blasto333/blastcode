// Local preview. A model can suggest inputs, never the expected result or instructions.
import { closeSync, constants, fstatSync, openSync, readSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";

function requireThat(ok, message) {
  if (!ok) throw new Error(message);
}

// Reject duplicate keys and rounded decimal literals before reviewing a proposal.
function read(path) {
  let fd;
  try {
    fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    const stat = fstatSync(fd);
    if (!stat.isFile() || stat.size > 8192) throw Error();
    const bytes = Buffer.alloc(stat.size + 1);
    if (readSync(fd, bytes) !== stat.size) throw Error();
    const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(0, stat.size));
    // A colon outside a JSON string introduces one object member.
    let members = text.replace(/"(?:[^"\\]|\\.)*"/g, "").split(":").length - 1;
    const data = JSON.parse(text, (_, value, token) => {
      if (typeof value === "number" && !/^(0|[1-9][0-9]*)$/.test(token.source)) throw Error();
      if (value && typeof value === "object" && !Array.isArray(value)) members -= Object.keys(value).length;
      return value;
    });
    if (members !== 0) throw Error();
    return data;
  } catch {
    throw Error("Use a regular UTF-8 JSON file up to 8 KiB with unique keys and unsigned whole numbers.");
  } finally {
    if (fd !== undefined) closeSync(fd);
  }
}

function exact(row, keys) {
  requireThat(row && typeof row === "object" && !Array.isArray(row) &&
    Object.keys(row).length === keys.length && keys.every(k => Object.hasOwn(row, k)),
    "Unexpected fields. Use the example format and omit answers, examples and private data.");
}

const money = { min: 0, max: 4294967295 };
const discount = { min: 0, max: 100 };
const seats = { min: 0, max: 5 };
const operations = new Map([
  ["room.seats.v1", {
    purpose: "Show how many seats are left in a five-seat class.",
    inputs: { guests: seats }, output: seats,
    priority: ({ guests }) => guests === seats.max ? 2 : guests === 0 ? 1 : 0,
    ask: ({ guests }) => guests === seats.max
      ? "What should the app show when all five seats are taken?"
      : "What should the app show for " + guests + (guests === 1 ? " guest?" : " guests?"),
  }],
  ["shop.price.v1", {
    purpose: "Calculate the discounted price in whole cents.",
    inputs: { cents: money, pct: discount }, output: money,
    priority: ({ cents, pct }) => cents === 0 ? 0 : pct === discount.max ? 2 : pct === 0 ? 1 : 0,
    ask: ({ cents, pct }) => "What should a " + cents + "-cent order cost with " + pct + "% off?",
  }],
]);

function validateContext(context) {
  exact(context, ["version", "operation", "revision", "purpose", "inputs", "output"]);
  const signature = operations.get(context.operation);
  requireThat(context.version === 1 && signature &&
    Number.isSafeInteger(context.revision) && context.revision >= 1 && context.revision <= money.max &&
    isDeepStrictEqual(context.inputs, signature.inputs) &&
    isDeepStrictEqual(context.output, signature.output), "Use a supported operation and signature.");
  requireThat(context.purpose === signature.purpose, "Use the exact purpose from the matching sample context.");
}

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

function checkId(id) {
  requireThat(typeof id === "string" && /^[a-z][a-z0-9_-]{0,47}$/.test(id), "Use a short scenario ID.");
}

function checkInputs(context, inputs) {
  exact(inputs, Object.keys(context.inputs));
  for (const [key, { min, max }] of Object.entries(context.inputs)) {
    requireThat(Number.isSafeInteger(inputs[key]) && min <= inputs[key] && inputs[key] <= max,
      key + " must be a whole number from " + min + " to " + max + ".");
  }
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
    const result = mode === "--review" ? review(context, read(saved), extra.map(read)) : draft(context, read(saved));
    console.log(JSON.stringify(result, null, 2));
  }
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
