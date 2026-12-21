// Offline examples only. No service calls, credential resolution or commands.
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual as same } from "node:util";
import { exact, read, requireThat } from "./context.mjs";

const stages = ["develop", "build", "deploy"];
// Labels live only in this table. A saved app must explicitly list the
// matching stage and scope. Never search for a substitute label.
const samples = new Map([
  ["steakhouse", {
    title: "Alder & Ember",
    inventory: "vibe-steakhouse.json", suggestions: "vibe-steakhouse-replies.json",
    connections: ["Cloudflare"],
    tasks: {
      develop: { task: "Menu preview", service: "Cloudflare", scope: "group", label: "Menu preview" },
      build: { task: "Mobile build", service: "Codemagic" },
      deploy: { task: "Restaurant site", service: "Cloudflare", scope: "app", label: "Dining site" },
    },
  }],
  ["shop", {
    title: "Shop",
    inventory: "vibe-shop.json", suggestions: "vibe-shop-replies.json",
    connections: ["AWS", "Codemagic"],
    tasks: {
      develop: { task: "Catalog", service: "AWS", scope: "account", label: "Catalog archive" },
      build: { task: "Mobile build", service: "Codemagic", scope: "app", label: "Shop build" },
      deploy: { task: "Shop page", service: "AWS", scope: "app", label: "Shop site" },
    },
  }],
]);

const invalid = "Check the offline sample and its revision.";
const local = file => read(new URL(file, import.meta.url));

function inventoryFor(app, sample, data) {
  exact(data, ["app", "revision", "connections", "secretReferences"]);
  requireThat(data.app === app && data.revision === 1 && same(data.connections, sample.connections) &&
    Array.isArray(data.secretReferences) && data.secretReferences.length <= stages.length, invalid);
  const references = new Set();
  for (const row of data.secretReferences) {
    exact(row, ["stage", "scope"]);
    requireThat(stages.includes(row.stage) && !references.has(row.stage), invalid);
    const expected = sample.tasks[row.stage];
    requireThat(data.connections.includes(expected.service) && expected.scope === row.scope, invalid);
    references.add(row.stage);
  }
  return stages.map(stage => {
    const { task, service, scope, label } = sample.tasks[stage];
    const status = data.connections.includes(service) ? "connected" : "recommended";
    requireThat(status !== "connected" || references.has(stage), invalid);
    return { stage, task, service, status, secretReferences: references.has(stage) ? [{ scope, label }] : [] };
  });
}

// Only one bit of the synthetic inventory enters this prompt. The app,
// revision and stage belong to the local envelope, never a model reply.
function buildPrompt(connected) {
  return "Mobile build service " + (connected ? "connected." : "recommended.") +
    ' Suggest one topic. Return only {"topic":"existing"} for an existing account, ' +
    '{"topic":"schedule"} for build timing or {"topic":"none"} to stay quiet.\n';
}

function reviewBuild(app, saved, connected) {
  exact(saved, ["app", "revision", "stage", "replies"]);
  requireThat(saved.app === app && saved.revision === 1 && saved.stage === "build" &&
    Array.isArray(saved.replies) && saved.replies.length >= 1 && saved.replies.length <= 8, invalid);
  let existing = false;
  for (const reply of saved.replies) {
    exact(reply, ["topic"]);
    requireThat(["existing", "schedule", "none"].includes(reply.topic), invalid);
    if (reply.topic === "existing") existing = true;
  }
  return existing && !connected
    ? ["Does this app already have a Codemagic account it can use for builds?"] : [];
}

export function rehearse(app, stage, inventory, saved) {
  const sample = samples.get(app);
  requireThat(sample && (stage === undefined || stages.includes(stage)), invalid);
  const all = inventoryFor(app, sample, inventory === undefined ? local(sample.inventory) : inventory);
  const dependencies = all.filter(row => stage === undefined || row.stage === stage);
  const connections = [...new Set(dependencies.filter(row => row.status === "connected").map(row => row.service))];
  const build = dependencies.find(row => row.stage === "build");
  const connected = build?.status === "connected";
  const questions = build ? reviewBuild(app, saved === undefined ? local(sample.suggestions) : saved, connected) : [];
  const view = { mode: "Blasto Vibe offline sample", app: sample.title, connections, dependencies, questions };
  return { view, prompt: build ? buildPrompt(connected) : null };
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const args = process.argv.slice(2);
    requireThat(args.length === 1 || args.length === 2, invalid);
    console.log(JSON.stringify(rehearse(...args).view, null, 2));
  } catch {
    console.error("Use steakhouse or shop with optional develop, build or deploy. Check the saved samples.");
    process.exitCode = 1;
  }
}
