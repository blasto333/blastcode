// Offline first draft only. Run node ai/job_093.mjs [OWNER.json] with Node 24.
// On Node 20.19, pass --harmony-json-parse-with-source before the script path.
// With no file, show this synthetic example. It never extends the saved catalog.
import { pathToFileURL } from "node:url";
import { checkId, checkInputs, exact, read, requireThat, validateContext } from "./context.mjs";

// Omit a row to leave that item undecided. Every included row needs an answer.
// "missing" means a successful lookup with no known price. An outage stays open.
export const sampleOwner = {
  "version": 3,
  "operation": "catalog.price.v1",
  "baseRevision": 0,
  "decisions": [
    { "id": "item-2", "item": 2, "priceCents": 0 },
    { "id": "item-3", "item": 3, "priceCents": { "missing": true } }
  ]
};

function example(context, row) {
  exact(row, ["id", "item", "priceCents"],
    "Supply only id, item and priceCents. Omit the entire row to leave an item undecided.");
  const { id, item, priceCents } = row;
  checkId(id);
  const inputs = { item };
  checkInputs(context, inputs);

  if (Number.isSafeInteger(priceCents)) {
    const { min, max } = context.output;
    requireThat(priceCents >= min && priceCents <= max, "Use a price within the catalog limits.");
    const cost = priceCents === 0 ? "is free" : "costs " + priceCents + (priceCents === 1 ? " cent" : " cents");
    return { id, rule: "Item " + item + " " + cost + ".", inputs, expected: priceCents };
  }

  const unknown = 'Supply whole cents or exactly {"missing":true} for no known price.';
  exact(priceCents, ["missing"], unknown);
  requireThat(priceCents.missing === true, unknown);
  return { id, rule: "Item " + item + " has no known price.", inputs, expected: { missing: true } };
}

export function draftCatalog(context, owner) {
  validateContext(context);
  exact(owner, ["version", "operation", "baseRevision", "decisions"],
    "Use only catalog owner decisions. Omit measurements, replies and approvals.");
  requireThat(context.operation === "catalog.price.v1" && context.revision === 1 &&
    owner.version === context.version && owner.operation === context.operation && owner.baseRevision === 0,
    "Use the version 3 catalog context and base revision zero for a new draft.");
  const { decisions } = owner;
  const { min, max } = context.inputs.item;
  requireThat(Array.isArray(decisions) && decisions.length >= 1 && decisions.length <= max - min + 1,
    "Supply at least one decision and at most one per catalog item.");
  const examples = [];
  for (const row of decisions) {
    const entry = example(context, row);
    requireThat(!examples.some(other => other.id === entry.id || other.inputs.item === entry.inputs.item),
      "Use a distinct ID and item for each decision.");
    examples.push(entry);
  }
  return { ...context, examples };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const files = process.argv.slice(2);
    requireThat(files.length <= 1, "Usage: node ai/job_093.mjs [OWNER.json]");
    const context = read(new URL("catalog-context.json", import.meta.url));
    const owner = files.length ? read(files[0]) : sampleOwner;
    console.log(JSON.stringify(draftCatalog(context, owner), null, 2));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
