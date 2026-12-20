// Independent shipping check. Read only the case, never generated code or rules.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const file = new URL("../examples/shipping/case.json", import.meta.url);
const { facts, options } = JSON.parse(readFileSync(file, "utf8"));
const { rush, ...withoutRush } = options;
assert.equal(facts.budget_cents, 1500);
assert.equal(facts.limit_cents, 1000);

function verdict(quote, limit) {
  if (quote.price_cents < 0 || quote.carbon_g < 0 ||
      quote.arrival_day < 0 || quote.arrival_day > facts.promised_day ||
      quote.price_cents > facts.budget_cents || (facts.fragile && !quote.insured)) {
    return "rejected";
  }
  return quote.price_cents <= limit ? "allowed" : "needs_approval";
}

function pair(quote) {
  return [verdict(quote, facts.limit_cents), verdict(quote, facts.budget_cents)];
}

function preferred(quotes, limit) {
  const allowed = Object.keys(quotes).filter(id => verdict(quotes[id], limit) === "allowed");
  return allowed.sort((a, b) => quotes[a].carbon_g - quotes[b].carbon_g ||
    quotes[a].price_cents - quotes[b].price_cents)[0];
}

assert.deepEqual(Object.keys(options).sort(), ["bike", "cheap", "rush", "van"]);
assert.deepEqual(pair(options.bike), ["allowed", "allowed"]);
assert.deepEqual(pair(options.van), ["allowed", "allowed"]);
assert.deepEqual(pair(rush), ["needs_approval", "allowed"]);
assert.deepEqual(pair(options.cheap), ["rejected", "rejected"]);
for (const quotes of [options, withoutRush]) {
  assert.equal(preferred(quotes, facts.limit_cents), "bike");
  assert.equal(preferred(quotes, facts.budget_cents), "bike");
}

// Without rush, the remaining quotes mask the change. Vary only the bike price.
const expected = [];
const expanded = [];
for (let cents = 0; cents <= facts.budget_cents; cents++) {
  const statuses = pair({ ...withoutRush.bike, price_cents: cents });
  expected.push(statuses);
  if (statuses[0] !== "allowed" && statuses[1] === "allowed") expanded.push(cents);
}
assert.equal(expected.length, 1501);
assert.equal(expanded.length, 500);
assert.equal(expanded[0], 1001);
assert.equal(expanded.at(-1), 1500);

// Row index is price in cents. Check every verdict, including unchanged prices.
export function checkSweep(rows) {
  assert.ok(Array.isArray(rows));
  assert.equal(rows.length, expected.length);
  for (const [cents, statuses] of expected.entries()) {
    assert.deepEqual(rows[cents], statuses, "Bike price " + cents + " cents");
  }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  console.log("Only rush gains permission. Bike stays preferred with or without rush.");
  console.log("Of 1,501 bike prices, 500 gain permission from $10.01 through $15.00.");
}
