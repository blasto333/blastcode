// Offline examples only. No service calls, credential resolution or commands.
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual as same } from "node:util";
import { exact, read, requireThat } from "./context.mjs";

const stages = ["develop", "build", "deploy"];
// Labels live only in this table. A saved app must explicitly list the
// matching stage and scope. Never search for a substitute label.
function steakhouse(revision, service, file, buildLabel) {
  return {
    app: "steakhouse", title: "Alder & Ember", revision,
    inventory: file + ".json", suggestions: file + "-replies.json",
    connections: buildLabel ? ["Cloudflare", service] : ["Cloudflare"],
    tasks: {
      develop: { task: "Menu preview", service: "Cloudflare", scope: "group", label: "Menu preview" },
      build: buildLabel
        ? { task: "Mobile build", service, scope: "app", label: buildLabel }
        : { task: "Mobile build", service },
      deploy: { task: "Restaurant site", service: "Cloudflare", scope: "app", label: "Dining site" },
    },
  };
}

// Pick the sample independently of both saved files, even if they agree.
const samples = new Map([
  ["steakhouse", steakhouse(1, "Codemagic", "vibe-steakhouse")],
  ["steakhouse@2", steakhouse(2, "Bitrise", "vibe-steakhouse-2")],
  ["steakhouse@3", steakhouse(3, "Bitrise", "vibe-steakhouse-3", "Restaurant build")],
  ["shop", {
    app: "shop", title: "Shop", revision: 1,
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

function checkSample(sample, data, fields) {
  exact(data, ["app", "revision", "buildService", ...fields]);
  requireThat(data.app === sample.app && data.revision === sample.revision &&
    data.buildService === sample.tasks.build.service, invalid);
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
    const status = data.connections.includes(service) ? "connected" : "recommended";
    requireThat(status !== "connected" || references.has(stage), invalid);
    return { stage, task, service, status, secretReferences: references.has(stage) ? [{ scope, label }] : [] };
  });
}

// Only one bit of the synthetic inventory enters this prompt. The app,
// revision, service and stage stay in the local files. Replies contain only a topic.
function buildPrompt(connected) {
  return "Mobile build service " + (connected ? "connected." : "recommended.") +
    ' Suggest one topic. Return only {"topic":"existing"} for an existing account, ' +
    '{"topic":"schedule"} for build timing or {"topic":"none"} to stay quiet.\n';
}

function reviewBuild(sample, saved, status) {
  checkSample(sample, saved, ["stage", "buildStatus", "replies"]);
  requireThat(saved.stage === "build" && saved.buildStatus === status &&
    Array.isArray(saved.replies) && saved.replies.length >= 1 && saved.replies.length <= 8, invalid);
  let existing = false;
  for (const reply of saved.replies) {
    exact(reply, ["topic"]);
    requireThat(["existing", "schedule", "none"].includes(reply.topic), invalid);
    if (reply.topic === "existing") existing = true;
  }
  return existing && status === "recommended"
    ? [`Does this app already have a ${sample.tasks.build.service} account it can use for builds?`] : [];
}

export function rehearse(selection, stage, inventory, saved) {
  const sample = samples.get(selection);
  requireThat(sample && (stage === undefined || stages.includes(stage)), invalid);
  const all = inventoryFor(sample, inventory === undefined ? local(sample.inventory) : inventory);
  const dependencies = all.filter(row => stage === undefined || row.stage === stage);
  const connections = [...new Set(dependencies.filter(row => row.status === "connected").map(row => row.service))];
  const build = dependencies.find(row => row.stage === "build");
  const questions = build ? reviewBuild(sample, saved === undefined ? local(sample.suggestions) : saved, build.status) : [];
  const view = { mode: "Blasto Vibe offline sample", app: sample.title, connections, dependencies, questions };
  return { view, prompt: build ? buildPrompt(build.status === "connected") : null };
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const args = process.argv.slice(2);
    requireThat(args.length === 1 || args.length === 2, invalid);
    console.log(JSON.stringify(rehearse(...args).view, null, 2));
  } catch {
    console.error("Use steakhouse, steakhouse@2, steakhouse@3 or shop with optional develop, build or deploy. Check the saved samples.");
    process.exitCode = 1;
  }
}
