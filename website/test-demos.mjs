// Exercise the same restricted WebAssembly host used by the example buttons.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runDemo } from "./public/runner.js";

const directory = new URL("./public/demos/", import.meta.url);
const examples = JSON.parse(await readFile(new URL("index.json", directory), "utf8"));
globalThis.fetch = async url => {
  assert.equal(url.protocol, "file:");
  assert.ok(url.href.startsWith(directory.href));
  return new Response(await readFile(url));
};
for (const [slug, example] of Object.entries(examples)) {
  assert.equal(await runDemo(slug, example.args), example.output, slug);
  console.log(slug + " matches native output");
}
assert.deepEqual(examples.gate.args, ["Alex", "4", "3"]);
assert.equal(examples.gate.output, "Alex\n");
assert.equal(await runDemo("gate", ["Alex", "4", "5"]), "Waitlist\n");
assert.equal(await runDemo("gate", ["Zoë Li", "4", "4"]), "Zoë Li\n");
await assert.rejects(runDemo("gate", ["a\0b", "4", "3"]), /Invalid argument/);
assert.deepEqual(examples.cart.args, ["5", "3"]);
assert.equal(examples.cart.output, "15\n");
assert.equal(await runDemo("cart", ["5", "0"]), "0\n");
assert.equal(await runDemo("cart", ["7", "4"]), "28\n");
assert.equal(await runDemo("cart", ["65535", "65535"]), "4294836225\n");
await assert.rejects(runDemo("unknown"), /Unknown demo/);
