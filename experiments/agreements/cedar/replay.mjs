// Independent policies and a fixed, local input. No Blasto compiler or model.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import cedar from "@cedar-policy/cedar-wasm/nodejs";
import { checkSweep } from "../tests/independent.mjs";

const read = path => readFileSync(new URL(path, import.meta.url), "utf8");
const { facts, options } = JSON.parse(read("../examples/shipping/case.json"));
const revisions = ["original", "proposed"];
for (const revision of revisions) {
  const parsed = cedar.preparsePolicySet(revision, { staticPolicies: read(revision + ".cedar") });
  assert.equal(parsed.type, "success", JSON.stringify(parsed.errors));
}

function decision(revision, action, id, quote) {
  const answer = cedar.statefulIsAuthorized({
    preparsedPolicySetId: revision,
    principal: { type: "Agent", id: "assistant" },
    action: { type: "Action", id: action },
    resource: { type: "Quote", id },
    entities: [],
    context: { facts, quote },
  });
  assert.equal(answer.type, "success", JSON.stringify(answer.errors));
  assert.deepEqual(answer.response.diagnostics.errors, []);
  return answer.response.decision === "allow";
}

// A denial by itself cannot tell a bad quote from one needing staff approval.
function pair(id, quote) {
  return revisions.map(revision => {
    const valid = decision(revision, "validate", id, quote);
    const automatic = decision(revision, "select", id, quote);
    assert.ok(valid || !automatic, "An invalid quote was authorized");
    return automatic ? "allowed" : valid ? "needs_approval" : "rejected";
  });
}

const { rush, ...withoutRush } = options;
assert.deepEqual(pair("rush", rush), ["needs_approval", "allowed"]);
for (const [id, quote] of Object.entries(withoutRush)) {
  const [before, after] = pair(id, quote);
  assert.equal(before, after);
}

assert.deepEqual(pair("cheap", withoutRush.cheap), ["rejected", "rejected"]);
for (const bad of [{ price_cents: -1 }, { price_cents: 1501 }, { insured: false },
                   { arrival_day: -1 }, { arrival_day: 6 }, { carbon_g: -1 }]) {
  assert.deepEqual(pair("bike", { ...withoutRush.bike, ...bad }), ["rejected", "rejected"]);
}

const rows = [];
const expanded = [];
for (let cents = 0; cents <= facts.budget_cents; cents++) {
  const row = pair("bike", { ...withoutRush.bike, price_cents: cents });
  rows.push(row);
  if (row[0] !== "allowed" && row[1] === "allowed") expanded.push(cents);
}
checkSweep(rows);
console.log("Cedar", cedar.getCedarVersion(), "matched both verdicts at", rows.length, "prices.");
console.log(expanded.length, "new automatic prices. First and last in cents:", expanded[0], expanded.at(-1));
