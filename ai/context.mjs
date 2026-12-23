import { closeSync, constants, fstatSync, openSync, readSync } from "node:fs";
import { isDeepStrictEqual } from "node:util";

export function requireThat(ok, message) {
  if (!ok) throw new Error(message);
}

// Reject duplicate keys and rounded decimal literals before reviewing a proposal.
export function read(path, limit = 8192) {
  let fd;
  try {
    fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    const stat = fstatSync(fd);
    if (!stat.isFile() || stat.size > limit) throw Error();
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
    throw Error("Use a regular UTF-8 JSON file up to " + limit / 1024 +
      " KiB with unique keys and unsigned whole numbers.");
  } finally {
    if (fd !== undefined) closeSync(fd);
  }
}

export function exact(row, keys, message = "Unexpected fields. Use the example format and omit answers, examples and private data.") {
  requireThat(row && typeof row === "object" && !Array.isArray(row) &&
    Object.keys(row).length === keys.length && keys.every(k => Object.hasOwn(row, k)), message);
}

const money = { min: 0, max: 4294967295 };
const discount = { min: 0, max: 100 };
const seats = { min: 0, max: 5 };
// cents is at most u32 and pct is at most 100, so the product is exact.
// A fraction requires a rounding decision. Never assume a rounding rule.
const fractional = ({ cents, pct }) => cents * pct % 100 !== 0;
export const operations = new Map([
  ["room.seats.v1", {
    version: 1,
    purpose: "Example app, not part of Blasto itself. Show how many seats are left in a five-seat class.",
    inputs: { guests: seats }, output: seats,
    priority: ({ guests }) => guests === seats.max ? 2 : guests === 0 ? 1 : 0,
    ask: ({ guests }) => guests === seats.max
      ? "What should the app show when all five seats are taken?"
      : "What should the app show for " + guests + (guests === 1 ? " guest?" : " guests?"),
  }],
  ["shop.price.v1", {
    version: 1,
    purpose: "Example app, not part of Blasto itself. Calculate the discounted price in whole cents.",
    inputs: { cents: money, pct: discount }, output: money,
    priority: inputs => {
      if (inputs.cents === 0) return 0;
      if (inputs.pct === discount.max) return 3;
      if (fractional(inputs)) return 2;
      return inputs.pct === 0 ? 1 : 0;
    },
    ask: inputs => {
      const order = inputs.cents + "-cent order";
      if (inputs.cents * inputs.pct % 100 === 50) {
        return "How should the shop round half a cent when a " + order + " is " + inputs.pct + "% off?";
      }
      const discount = " with " + inputs.pct + "% off?";
      return fractional(inputs)
        ? "How should the shop round the price of a " + order + discount
        : "What should a " + order + " cost" + discount;
    },
  }],
  ["catalog.price.v1", {
    version: 3,
    purpose: "Example app, not part of Blasto itself. Look up an item's price in cents.",
    inputs: { item: { min: 1, max: 3, unit: "item-id" } },
    output: { ...money, unit: "cents", allowMissing: true },
    priority: () => 1,
    ask: ({ item }) => "What should the catalog show for item " + item + "?",
  }],
]);

export function validateContext(context) {
  exact(context, ["version", "operation", "revision", "purpose", "inputs", "output"]);
  const signature = operations.get(context.operation);
  requireThat(signature && context.version === signature.version &&
    Number.isSafeInteger(context.revision) && context.revision >= 1 && context.revision <= money.max &&
    isDeepStrictEqual(context.inputs, signature.inputs) &&
    isDeepStrictEqual(context.output, signature.output), "Use a supported operation and signature.");
  requireThat(context.purpose === signature.purpose, "Use the exact purpose from the matching sample context.");
}

export function checkId(id) {
  requireThat(typeof id === "string" && /^[a-z][a-z0-9_-]{0,47}$/.test(id), "Use a short scenario ID.");
}

export function checkInputs(context, inputs) {
  exact(inputs, Object.keys(context.inputs));
  for (const [key, { min, max }] of Object.entries(context.inputs)) {
    requireThat(Number.isSafeInteger(inputs[key]) && min <= inputs[key] && inputs[key] <= max,
      key + " must be a whole number from " + min + " to " + max + ".");
  }
}
