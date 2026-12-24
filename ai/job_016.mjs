import { readFileSync } from "node:fs";
// node ai/job_016.mjs — two handwritten suggestion sets, no model or chat.
import assert from "node:assert/strict";
import { rehearse } from "./vibe.mjs";
import restaurant from "./vibe-steakhouse.json" with { type: "json" };
import shop from "./vibe-shop.json" with { type: "json" };
import restaurantA from "./vibe-steakhouse-replies.json" with { type: "json" };
import shopA from "./vibe-shop-replies.json" with { type: "json" };
const builds = JSON.parse(readFileSync(new URL("../spec/website/growth-build.blastospec", import.meta.url)));
const prices = JSON.parse(readFileSync(new URL("../spec/shop.blastospec", import.meta.url)));
import buildReport from "./restaurant/blasto-native-build.json" with { type: "json" };
import priceReport from "../spec/results.json" with { type: "json" };

// The project owns the rules and examples. These open choices are based on
// QUESTIONS.md. A quiet review settles none of them.
const projects = new Map([
  ["steakhouse", {
    inventory: restaurant, report: buildReport,
    record: {
      app: "steakhouse", revision: 1, stage: "build", spec: builds,
      pending: ["Existing build account", "Whether to ask about timing", "Owner approval for this build"],
    },
  }],
  ["shop", {
    inventory: shop, report: priceReport,
    record: {
      app: "shop", revision: 1, stage: "build", spec: prices,
      pending: ["Full discount", "Half-cent rounding"],
    },
  }],
]);

// B has its own saved headers and topics, independent of A's suggestions.
const restaurantB = {
  "app": "steakhouse", "revision": 1, "stage": "build", "buildService": "Build service",
  "buildStatus": "recommended", "replies": [{ "topic": "schedule" }]
};
const shopB = {
  "app": "shop", "revision": 1, "stage": "build", "buildService": "Build service",
  "buildStatus": "connected", "replies": [{ "topic": "none" }]
};

// Replay the two fixed reports locally. The older shop report only has IDs.
// A reported result, including a failure, never replaces an expected answer.
function replay(spec, report) {
  const { version, operation, revision, inputs, output, examples } = spec;
  const { results, ...header } = report;
  const measured = version === 2;
  assert.deepEqual(header, measured
    ? { version, operation, revision, target: "blasto-native", inputs, output }
    : { version, operation, revision });
  const byId = new Map(results.map(row => [row.id, row]));
  assert.equal(byId.size, results.length);
  assert.equal(byId.size, examples.length);
  return examples.map(({ id, inputs, expected }) => {
    const { actual, ...identity } = byId.get(id);
    assert.deepEqual(identity, measured ? { id, inputs } : { id });
    assert.ok(Number.isInteger(actual) && actual >= output.min && actual <= output.max);
    return id + (actual === expected ? " match" : " mismatch");
  });
}

function visit(selection, record, saved) {
  // Select the local inventory independently. No permissions, service labels,
  // prior questions or suggestions are part of the serialized project record.
  const project = projects.get(selection);
  assert.deepEqual(record, project.record);
  const { view, prompt } = rehearse(selection, record.stage, project.inventory, saved);
  const { questions, ...services } = view;
  const tests = replay(record.spec, project.report);
  return { handoff: JSON.stringify(record), tests, services, prompt, questions };
}

function switchAssistants(app, first, second) {
  const { record } = projects.get(app);
  assert.notDeepEqual(first.replies, second.replies);
  const a = visit(app, structuredClone(record), first);
  // The only data carried from the first visit is the JSON project record.
  const b = visit(app, JSON.parse(a.handoff), second);
  assert.deepEqual(JSON.parse(b.handoff), record);
  assert.deepEqual(b.services, a.services);
  assert.deepEqual(b.tests, a.tests);
  assert.equal(b.prompt, a.prompt);
  assert.equal(Buffer.byteLength(b.prompt), app === "steakhouse" ? 184 : 182);
  // The prompt says "Mobile build service", so match the sample label by its capital letter.
  assert.doesNotMatch(b.prompt, /Build service/);
  assert.doesNotMatch(b.prompt, /steakhouse|shop|hosting|second build|approval|pending|expected|discount/i);

  // Reject changes even if the saved suggestion would have produced silence.
  const changed = edit => {
    const copy = JSON.parse(a.handoff);
    edit(copy);
    assert.throws(() => visit(app, copy, second));
  };
  changed(copy => copy.pending.pop());
  changed(copy => { copy.spec.examples[0].rule = "Replaced"; });
  changed(copy => copy.spec.examples.pop());
  changed(copy => { copy.spec.examples[0].expected += 1; });
  changed(copy => { copy.transcript = []; });
  for (const bad of [
    { ...second, revision: 2 },
    { ...second, pending: [] },
    { ...second, stage: "deploy" },
    { ...second, replies: [...second.replies, { topic: "schedule", answer: "today" }] },
    { ...second, replies: [...second.replies, { topic: "existing", approved: true }] },
    { ...second, replies: [...second.replies, { topic: "none", command: "ignored" }] },
  ]) assert.throws(() => visit(app, JSON.parse(a.handoff), bad));

  return { a, b };
}

function demonstrate() {
  const dining = switchAssistants("steakhouse", restaurantA, restaurantB);
  const shopping = switchAssistants("shop", shopA, shopB);
  assert.throws(() => visit("shop", JSON.parse(dining.a.handoff), shopB));
  assert.throws(() => visit("steakhouse", JSON.parse(shopping.a.handoff), restaurantB));
  assert.throws(() => visit("shop", JSON.parse(shopping.a.handoff), restaurantB));
  assert.throws(() => visit("steakhouse", JSON.parse(dining.a.handoff), shopB));
  assert.throws(() => rehearse("shop", "build", restaurant, shopB));
  assert.throws(() => rehearse("steakhouse", "build", shop, restaurantB));

  // Hypothetical preferences stay here in the evaluator, outside both visits.
  const wanted = "Does this app already have a Build service account it can use for builds?";
  assert.deepEqual(dining.a.questions, [wanted]);
  assert.deepEqual(dining.b.questions, []);
  assert.deepEqual(shopping.a.questions, []);
  assert.deepEqual(shopping.b.questions, []);
  assert.deepEqual(dining.b.services.connections, []);
  assert.deepEqual(shopping.b.services.connections, ["Build service"]);
  assert.deepEqual(dining.b.tests, ["suggested match", "disconnected match", "pending mismatch", "approved match"]);
  assert.deepEqual(shopping.b.tests, ["discount match", "empty match"]);

  console.log("Steakhouse — A asked about an existing account. B suggested timing and missed the question.");
  console.log("Shop — The account was already connected. Both reviews correctly stayed quiet.");
  for (const { b } of [dining, shopping]) {
    const { app, revision, spec, pending } = JSON.parse(b.handoff);
    console.log(app, "revision", revision, "kept", spec.operation);
    console.log("  Still open —", pending.join(", "));
    console.log("  Both visits —", b.tests.join(", "));
  }
}

try {
  demonstrate();
} catch {
  console.error("Vibe handoff check failed. Check the fixed samples, project records and saved suggestions.");
  process.exitCode = 1;
}
