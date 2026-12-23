// Offline examples only. No service calls, credential resolution or commands.
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual as same } from "node:util";
import { exact, read, requireThat } from "./context.mjs";

const stages = ["develop", "build", "deploy"];
// Labels live only in this table. A saved app must explicitly list the
// matching stage and scope. Never search for a substitute label.
function steakhouse(revision, service, file, buildStatus) {
  const connected = buildStatus === "connected";
  return {
    app: "steakhouse", title: "Alder & Ember", revision, buildStatus,
    inventory: file + ".json", suggestions: file + "-replies.json",
    connections: connected ? ["Hosting service", service] : ["Hosting service"],
    tasks: {
      develop: { task: "Menu preview", service: "Hosting service", scope: "group", label: "Menu preview" },
      build: connected
        ? { task: "Mobile build", service, scope: "app", label: "Restaurant build" }
        : { task: "Mobile build", service },
      deploy: { task: "Restaurant site", service: "Hosting service", scope: "app", label: "Dining site" },
    },
  };
}

// Pick the sample independently of both saved files, even if they agree.
const samples = new Map([
  ["steakhouse", steakhouse(1, "Build service", "vibe-steakhouse", "recommended")],
  ["steakhouse@2", steakhouse(2, "Backup build service", "vibe-steakhouse-2", "recommended")],
  ["steakhouse@3", steakhouse(3, "Backup build service", "vibe-steakhouse-3", "connected")],
  ["steakhouse@4", steakhouse(4, "Backup build service", "vibe-steakhouse-4", "disconnected")],
  ["shop", {
    app: "shop", title: "Shop", revision: 1, buildStatus: "connected",
    inventory: "vibe-shop.json", suggestions: "vibe-shop-replies.json",
    connections: ["Shop hosting service", "Build service"],
    tasks: {
      develop: { task: "Catalog", service: "Shop hosting service", scope: "account", label: "Catalog archive" },
      build: { task: "Mobile build", service: "Build service", scope: "app", label: "Shop build" },
      deploy: { task: "Shop page", service: "Shop hosting service", scope: "app", label: "Shop site" },
    },
  }],
]);

const invalid = "Check the offline sample and its revision.";
const local = file => read(new URL(file, import.meta.url));

function checkSample(sample, data, fields) {
  exact(data, ["app", "revision", "buildService", "buildStatus", ...fields]);
  requireThat(data.app === sample.app && data.revision === sample.revision &&
    data.buildService === sample.tasks.build.service && data.buildStatus === sample.buildStatus, invalid);
}

function inventoryFor(sample, data) {
  checkSample(sample, data, ["connections", "secretReferences"]);
  requireThat(same(data.connections, sample.connections) &&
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
    // Both a recommendation and a disconnection lack a build reference.
    const status = stage === "build" ? sample.buildStatus : "connected";
    requireThat((status === "connected") === references.has(stage), invalid);
    return { stage, task, service, status, secretReferences: references.has(stage) ? [{ scope, label }] : [] };
  });
}

// Only the selected sample's build status varies in the prompt.
function buildPrompt(status) {
  return `Mobile build service ${status}.` +
    ' Suggest one topic. Return only {"topic":"existing"} for an existing account, ' +
    '{"topic":"schedule"} for build timing or {"topic":"none"} to stay quiet.\n';
}

function reviewBuild(sample, saved) {
  checkSample(sample, saved, ["stage", "replies"]);
  requireThat(saved.stage === "build" &&
    Array.isArray(saved.replies) && saved.replies.length >= 1 && saved.replies.length <= 8, invalid);
  let existing = false;
  for (const reply of saved.replies) {
    exact(reply, ["topic"]);
    requireThat(["existing", "schedule", "none"].includes(reply.topic), invalid);
    if (reply.topic === "existing") existing = true;
  }
  return existing && sample.buildStatus === "recommended"
    ? [`Does this app already have a ${sample.tasks.build.service} account it can use for builds?`] : [];
}

export function rehearse(selection, stage, inventory, saved) {
  const sample = samples.get(selection);
  requireThat(sample && (stage === undefined || stages.includes(stage)), invalid);
  const all = inventoryFor(sample, inventory === undefined ? local(sample.inventory) : inventory);
  const dependencies = all.filter(row => stage === undefined || row.stage === stage);
  const connections = [...new Set(dependencies.filter(row => row.status === "connected").map(row => row.service))];
  const build = dependencies.find(row => row.stage === "build");
  const questions = build ? reviewBuild(sample, saved === undefined ? local(sample.suggestions) : saved) : [];
  const view = { mode: "Blasto Vibe offline sample", app: sample.title, connections, dependencies, questions };
  return { view, prompt: build ? buildPrompt(build.status) : null };
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const args = process.argv.slice(2);
    requireThat(args.length === 1 || args.length === 2, invalid);
    console.log(JSON.stringify(rehearse(...args).view, null, 2));
  } catch {
    console.error("Use steakhouse, steakhouse@2, steakhouse@3, steakhouse@4 or shop with optional develop, build or deploy. Check the saved samples.");
    process.exitCode = 1;
  }
}
