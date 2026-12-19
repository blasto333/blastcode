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
  assert.equal(await runDemo(slug), example.output, slug);
  console.log(slug + " matches native output");
}
await assert.rejects(runDemo("unknown"), /Unknown demo/);
