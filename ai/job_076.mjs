// Offline example for Node 24. Run with node ai/job_076.mjs.
// The preview, phone apps and website all render the restaurant's menu.
// These synthetic versions are independent of Vibe's service revisions.
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual as same } from "node:util";
import { exact, requireThat } from "./context.mjs";
import { rehearse } from "./vibe.mjs";

const versions = { "menu-library": "1.4.0", "mobile-build-tool": "2.0.0" };
const uses = {
  "steakhouse/develop": ["menu-library"],
  "steakhouse/build": ["menu-library", "mobile-build-tool"],
  "steakhouse/deploy": ["menu-library"]
};

// Each change starts at the same baseline. Handwritten replies predict task
// IDs only. They cannot select versions, change the inventory or start work.
const changes = [
  {
    "name": "menu-library", "to": "1.4.1",
    "replies": [
      ["steakhouse/deploy", "steakhouse/develop", "steakhouse/build"],
      ["steakhouse/develop", "steakhouse/deploy"]
    ]
  },
  {
    "name": "mobile-build-tool", "to": "2.0.1",
    "replies": [["steakhouse/build"], ["steakhouse/build", "shop/build"]]
  },
  {
    "name": "menu-library", "to": "1.4.0",
    "replies": [[], ["steakhouse/develop"]]
  }
];

// Use only task identities from the checked Vibe samples. Both apps call
// their build "Mobile build", so a display name cannot identify a consumer.
function tasks(app) {
  return rehearse(app).view.dependencies.map(({ stage, task }) => ({
    id: app + "/" + stage, task,
  }));
}

function summary(rows, pins) {
  return Object.fromEntries(rows.map(({ id, task }) => {
    const packages = {};
    for (const name of uses[id] ?? []) {
      requireThat(Object.hasOwn(pins, name), "Missing sample version.");
      packages[name] = pins[name];
    }
    return [id, { task, packages }];
  }));
}

export function dependencyReview() {
  const restaurant = tasks("steakhouse");
  const shop = tasks("shop");
  exact(uses, restaurant.map(row => row.id));
  const before = summary(restaurant, versions);
  const originalShop = summary(shop, versions);

  const comparisons = changes.map(({ name, to, replies }) => {
    requireThat(Object.hasOwn(versions, name), "Unknown sample package.");
    const next = { ...versions, [name]: to };
    const after = summary(restaurant, next);
    const shopUnchanged = same(originalShop, summary(shop, next));
    requireThat(shopUnchanged, "Unexpected shop change.");
    const affected = Object.keys(before).filter(id => !same(before[id], after[id]));
    // Order is immaterial, but a repeated ID cannot make up for a missing one.
    const expected = [...affected].sort();
    const reviews = replies.map(ids => same([...ids].sort(), expected) ? "exact" : "mistaken");
    return { name, from: versions[name], to, affected, shopUnchanged, reviews };
  });
  return { tasks: before, comparisons };
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    requireThat(process.argv.length === 2, "This example takes no arguments.");
    console.log(JSON.stringify(dependencyReview(), null, 2));
  } catch {
    console.error("Check the offline Vibe samples and run node ai/job_076.mjs with no arguments.");
    process.exitCode = 1;
  }
}
