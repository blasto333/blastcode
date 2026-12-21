import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual as same } from "node:util";
import { read } from "./context.mjs";
import { rehearse } from "./vibe.mjs";

const question = "Does this app already have a Codemagic account it can use for builds?";
const local = file => read(new URL(file, import.meta.url));
const command = fileURLToPath(new URL("vibe.mjs", import.meta.url));

function run(...args) {
  const result = spawnSync(process.execPath, [command, ...args],
    { encoding: "utf8", env: {}, timeout: 5000, maxBuffer: 4096 });
  assert.ok(!result.error && !(result.stdout + result.stderr).includes("PRIVATE"));
  return result;
}

function checkViews(app, title, rows, bytes) {
  const whole = rehearse(app);
  const dependencies = [];
  const connections = new Set();
  for (const [stage, task, service, status, scope, label] of rows) {
    const { view, prompt } = rehearse(app, stage);
    const dependency = { stage, task, service, status, secretReferences: scope ? [{ scope, label }] : [] };
    dependencies.push(dependency);
    if (status === "connected") connections.add(service);
    assert.deepEqual(view, {
      mode: "Blasto Vibe offline sample", app: title, connections: status === "connected" ? [service] : [],
      dependencies: [dependency], questions: status === "recommended" ? [question] : [],
    });
    assert.equal(stage === "build" ? whole.prompt : null, prompt);
    const result = run(app, stage);
    assert.ok(result.status === 0 && !result.stderr && same(JSON.parse(result.stdout), view));
  }
  assert.deepEqual(whole.view, {
    mode: "Blasto Vibe offline sample", app: title, connections: [...connections], dependencies,
    questions: app === "steakhouse" ? [question] : [],
  });
  const result = run(app);
  assert.ok(result.status === 0 && !result.stderr && same(JSON.parse(result.stdout), whole.view));
  assert.ok(whole.prompt.endsWith("\n") && Buffer.byteLength(whole.prompt) === bytes && bytes <= 512);
  assert.ok(!/steakhouse|shop|AWS|Codemagic|Cloudflare|Alder|Ember|Menu|Dining|Restaurant|Catalog|group|label|revision|PRIVATE/i.test(whole.prompt));
  return whole;
}

function checkFailures() {
  const inventory = local("vibe-steakhouse.json");
  const saved = local("vibe-steakhouse-replies.json");
  const [preview, site] = inventory.secretReferences;
  const invalid = (data, replies = saved) => assert.throws(() => rehearse("steakhouse", "build", data, replies),
    error => !error.message.includes("PRIVATE"));
  invalid(local("vibe-shop.json"));
  invalid(inventory, local("vibe-shop-replies.json"));
  invalid({ ...inventory, revision: 2 });
  invalid({ ...inventory, connections: ["Cloudflare", "Codemagic"] });
  invalid({ ...inventory, notes: "PRIVATE" });
  for (const row of [
    preview, { ...preview, value: "PRIVATE" },
    { ...site, stage: "build" }, { ...site, scope: "group" }, { ...site, label: "PRIVATE" },
    { ...site, label: "Shop site" }, { ...site, stage: "__proto__" },
  ]) invalid({ ...inventory, secretReferences: [preview, row] });
  invalid({ ...inventory, secretReferences: [{ ...preview, scope: "app" }, site] });
  invalid({ ...inventory, secretReferences: [{ ...preview, scope: "account" }, site] });
  for (const edit of [
    { stage: "deploy" }, { revision: 2 }, { replies: [] }, { replies: Array(9).fill({ topic: "existing" }) },
    ...[{ topic: "existing", approved: true }, { topic: "PRIVATE" }, { topic: "none", command: "PRIVATE" }]
      .map(bad => ({ replies: [...saved.replies, bad] })),
  ]) invalid(inventory, { ...saved, ...edit });
  for (const args of [[], ["../PRIVATE"], ["__proto__"], ["shop", "PRIVATE"], ["steakhouse", "build", "PRIVATE"]]) {
    const result = run(...args);
    assert.ok(result.status === 1 && result.stdout === "" && result.stderr.trim());
  }

  // Neither an app nor a broader scope can fill in a missing reference.
  for (const app of ["steakhouse", "shop"]) {
    const data = local(app === "steakhouse" ? "vibe-steakhouse.json" : "vibe-shop.json");
    for (const { stage } of data.secretReferences) {
      const secretReferences = data.secretReferences.filter(row => row.stage !== stage);
      assert.throws(() => rehearse(app, stage, { ...data, secretReferences }));
      assert.throws(() => rehearse(app, undefined, { ...data, secretReferences }));
    }
  }
}

// Handwritten replies and hypothetical preferences, including two owners
// who want different questions from the same steakhouse suggestions.
function score() {
  const saved = local("vibe-steakhouse-replies.json");
  const topics = (...names) => ({ ...saved, replies: names.map(topic => ({ topic })) });
  const trials = [
    ["steakhouse", saved, "existing"],
    ["shop", undefined, null],
    ["steakhouse", topics("existing", "existing"), "existing"],
    ["shop", { ...topics("schedule"), app: "shop" }, null],
    ["steakhouse", topics("none"), "existing"],
    ["steakhouse", saved, "schedule"],
  ];
  return trials.map(([app, replies, wanted]) => {
    const { view, prompt } = rehearse(app, "build", undefined, replies);
    assert.equal(prompt, rehearse(app, "build").prompt);
    if (!view.questions.length) return wanted ? "missed" : "quiet";
    assert.deepEqual(view.questions, [question]);
    return wanted === "existing" ? "asked" : "wrong";
  });
}

export function checkVibe() {
  const first = checkViews("steakhouse", "Alder & Ember", [
    ["develop", "Menu preview", "Cloudflare", "connected", "group", "Menu preview"],
    ["build", "Mobile build", "Codemagic", "recommended"],
    ["deploy", "Restaurant site", "Cloudflare", "connected", "app", "Dining site"],
  ], 184);
  const second = checkViews("shop", "Shop", [
    ["develop", "Catalog", "AWS", "connected", "account", "Catalog archive"],
    ["build", "Mobile build", "Codemagic", "connected", "app", "Shop build"],
    ["deploy", "Shop page", "AWS", "connected", "app", "Shop site"],
  ], 182);
  assert.deepEqual(rehearse("steakhouse"), first);
  checkFailures();
  const results = score();
  assert.deepEqual(results, ["asked", "quiet", "asked", "quiet", "missed", "wrong"]);
  console.log("Blasto Vibe offline service review. Steakhouse and shop build prompt bytes", Buffer.byteLength(first.prompt),
    Buffer.byteLength(second.prompt), "Saved suggestions", results.join(", "));
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) checkVibe();
