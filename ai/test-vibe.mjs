import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual as same } from "node:util";
import { read } from "./context.mjs";
import { rehearse } from "./vibe.mjs";

const question = "Does this app already have a Build service account it can use for builds?";
const switchedQuestion = "Does this app already have a Backup build service account it can use for builds?";
const local = file => read(new URL(file, import.meta.url));
const command = fileURLToPath(new URL("vibe.mjs", import.meta.url));

function run(...args) {
  const result = spawnSync(process.execPath, [command, ...args],
    { encoding: "utf8", env: {}, timeout: 5000, maxBuffer: 4096 });
  assert.ok(!result.error && !(result.stdout + result.stderr).includes("PRIVATE"));
  return result;
}

function checkViews(app, title, rows, bytes, questions) {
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
      dependencies: [dependency], questions: stage === "build" ? questions : [],
    });
    assert.equal(stage === "build" ? whole.prompt : null, prompt);
    const result = run(app, stage);
    assert.ok(result.status === 0 && !result.stderr && same(JSON.parse(result.stdout), view));
  }
  assert.deepEqual(whole.view, {
    mode: "Blasto Vibe offline sample", app: title, connections: [...connections], dependencies, questions,
  });
  const result = run(app);
  assert.ok(result.status === 0 && !result.stderr && same(JSON.parse(result.stdout), whole.view));
  assert.ok(whole.prompt.endsWith("\n") && Buffer.byteLength(whole.prompt) === bytes && bytes <= 512);
  // The prompt says "Mobile build service", so match the sample label by its capital letter.
  assert.doesNotMatch(whole.prompt, /Build service/);
  assert.doesNotMatch(whole.prompt, /steakhouse|shop|hosting|backup build|Alder|Ember|Menu|Dining|Restaurant|Catalog/i);
  assert.doesNotMatch(whole.prompt, /group|label|revision|PRIVATE|credential|secret|token|sign ?up|approv/i);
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
  invalid({ ...inventory, connections: ["Hosting service", "Build service"] });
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
  for (const args of [[], ["../PRIVATE"], ["__proto__"], ["shop", "PRIVATE"],
    ["steakhouse", "build", "PRIVATE"], ["shop@2", "build"], ["steakhouse@5"], ["steakhouse@2", "PRIVATE"]]) {
    const result = run(...args);
    assert.ok(result.status === 1 && result.stdout === "" && result.stderr.trim());
  }

  // Neither an app nor a broader scope can fill in a missing reference.
  for (const [app, file] of [
    ["steakhouse", "vibe-steakhouse.json"], ["steakhouse@3", "vibe-steakhouse-3.json"],
    ["steakhouse@4", "vibe-steakhouse-4.json"], ["shop", "vibe-shop.json"],
  ]) {
    const data = local(file);
    for (const { stage } of data.secretReferences) {
      const secretReferences = data.secretReferences.filter(row => row.stage !== stage);
      assert.throws(() => rehearse(app, stage, { ...data, secretReferences }));
      assert.throws(() => rehearse(app, undefined, { ...data, secretReferences }));
    }
  }
}

function rejectPair(selection, data, replies) {
  for (const stage of ["build", undefined]) {
    assert.throws(() => rehearse(selection, stage, data, replies),
      error => !/PRIVATE|Restaurant build/.test(error.message));
  }
}

function checkSwitchFailures() {
  const first = local("vibe-steakhouse.json");
  const second = local("vibe-steakhouse-2.json");
  const old = local("vibe-steakhouse-replies.json");
  const current = local("vibe-steakhouse-2-replies.json");
  const third = local("vibe-steakhouse-3.json");
  const connected = local("vibe-steakhouse-3-replies.json");
  const fourth = local("vibe-steakhouse-4.json");
  const disconnected = local("vibe-steakhouse-4-replies.json");
  for (const [selection, inventory, saved, other, stale] of [
    ["steakhouse@2", second, current, first, old],
    ["steakhouse", first, old, second, current],
    ["steakhouse@3", third, connected, second, current],
    ["steakhouse@2", second, current, third, connected],
    ["steakhouse@4", fourth, disconnected, third, connected],
    ["steakhouse@3", third, connected, fourth, disconnected],
    ["steakhouse@4", fourth, disconnected, second, current],
    ["steakhouse@2", second, current, fourth, disconnected],
  ]) {
    const reject = (data, replies) => rejectPair(selection, data, replies);
    reject(other, stale); // A matching pair cannot select its own revision.
    reject(other, saved);
    reject(inventory, stale);
    reject(inventory, { ...stale, replies: [{ topic: "none" }] });
    // Bumping the revision cannot carry over an old service or connection status.
    reject({ ...other, revision: inventory.revision }, saved);
    reject(inventory, { ...stale, revision: saved.revision });
    reject({ ...other, revision: inventory.revision }, { ...stale, revision: saved.revision });
    const missingStatus = { ...saved };
    delete missingStatus.buildStatus;
    reject(inventory, missingStatus);
    const missingInventoryStatus = { ...inventory };
    delete missingInventoryStatus.buildStatus;
    reject(missingInventoryStatus, saved);
    reject(inventory, { ...saved, approved: true });
    reject(inventory, { ...saved, replies: [{ topic: "schedule", approved: true }] });
    for (const change of [{ revision: other.revision }, { buildService: "PRIVATE" },
      { buildStatus: "PRIVATE" }, { app: "shop" }]) {
      reject({ ...inventory, ...change }, saved);
      reject(inventory, { ...saved, ...change });
    }
    for (const extra of [{ buildService: other.buildService }, { buildStatus: stale.buildStatus },
      { approved: true }, { answer: "PRIVATE" }]) {
      reject(inventory, { ...saved, replies: [...saved.replies, { topic: "existing", ...extra }] });
    }
    assert.throws(() => rehearse(selection, "develop", other));
  }
  // Even with current headers, reject a leftover connection or reference.
  for (const extra of [{ connections: third.connections }, { secretReferences: third.secretReferences },
    { label: "Restaurant build" }, { credential: "PRIVATE" }]) {
    rejectPair("steakhouse@4", { ...fourth, ...extra }, disconnected);
  }
  for (const bad of [{ topic: "signup" }, { topic: "existing", approved: true },
    { topic: "none", label: "Restaurant build" }, { topic: "none", credential: "PRIVATE" }]) {
    const replies = [...disconnected.replies, bad];
    rejectPair("steakhouse@4", fourth, { ...disconnected, replies });
  }
  const [preview, build, site] = third.secretReferences;
  for (const extra of [{ scope: "group" }, { scope: "account" }, { label: "Shop build" }, { value: "PRIVATE" }]) {
    const secretReferences = [preview, { ...build, ...extra }, site];
    assert.throws(() => rehearse("steakhouse@3", "build", { ...third, secretReferences }),
      error => !error.message.includes("PRIVATE"));
  }
}

// Handwritten topics and hypothetical preferences. The preference stays
// outside the review, even for two owners with identical suggestions.
const topics = (saved, ...names) => ({ ...saved, replies: names.map(topic => ({ topic })) });
function score(trials, expectedQuestion) {
  return trials.map(([app, replies, wanted]) => {
    const { view, prompt } = rehearse(app, "build", undefined, replies);
    assert.equal(prompt, rehearse(app, "build").prompt);
    if (!view.questions.length) return wanted ? "missed" : "quiet";
    assert.deepEqual(view.questions, [expectedQuestion]);
    return wanted === "existing" ? "asked" : "wrong";
  });
}

function checkSteakhouse(selection, service, expectedQuestion) {
  return checkViews(selection, "Alder & Ember", [
    ["develop", "Menu preview", "Hosting service", "connected", "group", "Menu preview"],
    ["build", "Mobile build", service, "recommended"],
    ["deploy", "Restaurant site", "Hosting service", "connected", "app", "Dining site"],
  ], 184, [expectedQuestion]);
}

function checkConnectedTrials() {
  const saved = local("vibe-steakhouse-3-replies.json");
  const baseline = rehearse("steakhouse@3", "build");
  const reviewed = [];
  const askTiming = [];
  function outcome(asked, wanted) {
    if (asked) return wanted ? "asked" : "wrong";
    return wanted ? "missed" : "quiet";
  }
  for (const [suggestions, wanted] of [
    [topics(saved, "existing", "existing"), null],
    [topics(saved, "none"), null],
    [topics(saved, "existing"), "schedule"],
    [saved, "schedule"],
    [topics(saved, "schedule"), "schedule"],
    [topics(saved, "schedule"), null],
  ]) {
    const actual = rehearse("steakhouse@3", "build", undefined, suggestions);
    assert.deepEqual(actual, baseline); // No question or prompt change, even with repeated account suggestions.
    reviewed.push(outcome(actual.view.questions.length, wanted));

    // Compare asking about timing on the same trials, only here in the test.
    const timing = suggestions.replies.some(reply => reply.topic === "schedule");
    askTiming.push(outcome(timing, wanted));
  }
  assert.deepEqual(reviewed, ["quiet", "quiet", "missed", "missed", "missed", "quiet"]);
  assert.deepEqual(askTiming, ["quiet", "quiet", "missed", "asked", "asked", "wrong"]);
  console.log("After connecting. Prompt bytes", Buffer.byteLength(baseline.prompt),
    "Saved suggestions", reviewed.join(", "), "Timing experiment", askTiming.join(", "));
}

function checkDisconnectedTrials() {
  const saved = local("vibe-steakhouse-4-replies.json");
  const trials = [
    [saved, null],
    [saved, "existing"],
    [topics(saved, "none", "schedule"), null],
    [topics(saved, "existing", "none"), null],
    [topics(saved, "schedule", "existing"), "schedule"],
    [topics(saved, "none"), "existing"],
  ];
  const reviewed = score(trials.map(([reply, wanted]) => ["steakhouse@4", reply, wanted]), switchedQuestion);
  // Compare the same topics under the recommendation rule in the test only.
  const recommended = local("vibe-steakhouse-2-replies.json");
  const account = score(trials.map(([{ replies }, wanted]) =>
    ["steakhouse@2", { ...recommended, replies }, wanted]), switchedQuestion);
  assert.deepEqual(reviewed, ["quiet", "missed", "quiet", "quiet", "missed", "missed"]);
  assert.deepEqual(account, ["wrong", "asked", "quiet", "wrong", "wrong", "missed"]);
  console.log("After disconnecting. Prompt bytes", Buffer.byteLength(rehearse("steakhouse@4", "build").prompt),
    "Saved suggestions", reviewed.join(", "), "Recommendation rule", account.join(", "));
}

export function checkVibe() {
  const first = checkSteakhouse("steakhouse", "Build service", question);
  const switched = checkSteakhouse("steakhouse@2", "Backup build service", switchedQuestion);
  assert.equal(switched.prompt, first.prompt);
  const second = checkViews("shop", "Shop", [
    ["develop", "Catalog", "Shop hosting service", "connected", "account", "Catalog archive"],
    ["build", "Mobile build", "Build service", "connected", "app", "Shop build"],
    ["deploy", "Shop page", "Shop hosting service", "connected", "app", "Shop site"],
  ], 182, []);
  const connected = checkViews("steakhouse@3", "Alder & Ember", [
    ["develop", "Menu preview", "Hosting service", "connected", "group", "Menu preview"],
    ["build", "Mobile build", "Backup build service", "connected", "app", "Restaurant build"],
    ["deploy", "Restaurant site", "Hosting service", "connected", "app", "Dining site"],
  ], 182, []);
  assert.equal(connected.prompt, switched.prompt.replace("recommended.", "connected."));
  assert.equal(connected.prompt, second.prompt);
  const disconnected = checkViews("steakhouse@4", "Alder & Ember", [
    ["develop", "Menu preview", "Hosting service", "connected", "group", "Menu preview"],
    ["build", "Mobile build", "Backup build service", "disconnected"],
    ["deploy", "Restaurant site", "Hosting service", "connected", "app", "Dining site"],
  ], 185, []);
  assert.equal(disconnected.prompt, connected.prompt.replace("connected.", "disconnected."));
  assert.deepEqual(rehearse("steakhouse@3"), connected);
  assert.deepEqual(rehearse("steakhouse@4"), disconnected);
  assert.deepEqual(rehearse("steakhouse@2"), switched);
  assert.deepEqual(rehearse("steakhouse"), first);
  checkFailures();
  checkSwitchFailures();
  const saved = local("vibe-steakhouse-replies.json");
  const results = score([
    ["steakhouse", saved, "existing"],
    ["shop", undefined, null],
    ["steakhouse", topics(saved, "existing", "existing"), "existing"],
    ["shop", topics(local("vibe-shop-replies.json"), "schedule"), null],
    ["steakhouse", topics(saved, "none"), "existing"],
    ["steakhouse", saved, "schedule"],
  ], question);
  assert.deepEqual(results, ["asked", "quiet", "asked", "quiet", "missed", "wrong"]);
  console.log("Blasto Vibe offline service review. Steakhouse and shop build prompt bytes", Buffer.byteLength(first.prompt),
    Buffer.byteLength(second.prompt), "Saved suggestions", results.join(", "));

  const current = local("vibe-steakhouse-2-replies.json");
  const after = score([
    ["steakhouse@2", current, "existing"],
    ["steakhouse@2", topics(current, "none", "existing"), "existing"],
    ["steakhouse@2", topics(current, "none"), null],
    ["steakhouse@2", topics(current, "schedule"), null],
    ["steakhouse@2", topics(current, "schedule"), "schedule"],
    ["steakhouse@2", current, null],
  ], switchedQuestion);
  assert.deepEqual(after, ["asked", "asked", "quiet", "quiet", "missed", "wrong"]);
  console.log("After the mobile build switch. Prompt bytes", Buffer.byteLength(switched.prompt),
    "Saved suggestions", after.join(", "));
  checkConnectedTrials();
  checkDisconnectedTrials();
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) checkVibe();
