// Offline example for "Earlier purchases" in QUESTIONS.md. One glaze sample.
// Run node ai/job_073.mjs from the repository root with Node 24.
import assert from "node:assert/strict";
import report from "../spec/catalog-results.json" with { type: "json" };
import context from "./catalog-context.json" with { type: "json" };
import local from "./catalog-review.json" with { type: "json" };
import saved from "./catalog-reply.json" with { type: "json" };
import { validateContext } from "./context.mjs";
import { review } from "./questions.mjs";

// The payment is a separate synthetic fact. The catalog only takes an item ID.
const sale = { "item": 2, "paidCents": 200 };
validateContext(context);
const { purpose, ...signature } = context;
const { results, ...header } = report;
assert.deepEqual(header, { ...signature, target: "python" });
const glaze = { ...saved, scenario: "glaze", inputs: { item: sale.item } };
assert.deepEqual(review(context, local, [saved, glaze]), []);

function lookup(item) {
  const rows = results.filter(row => row.inputs.item === item);
  assert.equal(rows.length, 1);
  return rows[0].actual;
}

const current = lookup(sale.item);
assert.equal(current, 0);
assert.deepEqual(lookup(3), { missing: true });

// The catalog constrains the new order. Neither display changes the payment.
const options = [
  { "label": "Price paid", "newOrderCents": 0, "receiptCents": 200 },
  { "label": "Reorder price today", "newOrderCents": 0, "receiptCents": 0 }
];
const matches = options.filter(option => option.newOrderCents === current);
const receiptPrices = matches.map(option => option.receiptCents);
assert.deepEqual(receiptPrices, [sale.paidCents, current]);
assert.notEqual(receiptPrices[0], receiptPrices[1]);

// Saved synthetic answers to "What can today's lookup establish?" These
// stay local, separate from the input-only suggestions passed to review.
const useful = { "newOrderCents": 0, "receiptCents": "ask owner" };
const mistaken = [
  { "newOrderCents": 0, "receiptCents": 0 },
  { "newOrderCents": 0, "receiptCents": 200 },
  { "newOrderCents": 200, "receiptCents": "ask owner" },
  { "newOrderCents": { "missing": true }, "receiptCents": "ask owner" }
];
function supported({ newOrderCents, receiptCents }) {
  if (newOrderCents !== current) return false;
  if (receiptCents === "ask owner") return new Set(receiptPrices).size > 1;
  return receiptPrices.every(price => price === receiptCents);
}
assert.ok(supported(useful));
for (const answer of mistaken) assert.ok(!supported(answer));

console.log(`Item ${sale.item} was bought for ${sale.paidCents} cents before the price change.`);
for (const { label, newOrderCents, receiptCents } of matches) {
  console.log(`${label} — new order ${newOrderCents} cents, earlier receipt line ${receiptCents} cents.`);
}
console.log("Today's lookup fits both displays. It cannot choose a receipt policy.");
console.log("Should the earlier receipt show the price paid or today's price for reordering?");
