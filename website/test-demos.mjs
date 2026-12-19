// Exercise the same restricted WebAssembly host used by the example buttons.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Worker } from "node:worker_threads";
import { runDemo } from "./public/runner.js";

// Adapt Node worker_threads to the browser's dedicated worker interface.
globalThis.Worker = class extends Worker {
  constructor(url) {
    assert.equal(url.href, new URL("./public/demo-worker.js", import.meta.url).href);
    super(new URL("./test-worker.mjs", import.meta.url));
    this.on("message", data => this.onmessage({ data }));
    this.on("error", error => this.onerror(error));
  }
};

const directory = new URL("./public/demos/", import.meta.url);
const examples = JSON.parse(await readFile(new URL("index.json", directory), "utf8"));
globalThis.fetch = async (url, options) => {
  assert.equal(options.mode, "same-origin");
  assert.equal(options.credentials, "omit");
  assert.equal(options.redirect, "error");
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

await assert.rejects(runDemo("gate", ["é".repeat(129), "1", "1"]), /Invalid argument/);
await assert.rejects(runDemo("gate", ["1", "2", "3", "4"]), /Invalid argument/);
const fetchDemo = globalThis.fetch;
globalThis.fetch = async () => new Response(new Uint8Array(256 * 1024 + 1));
await assert.rejects(runDemo("hello"), /Demo too large/);
globalThis.fetch = async () => new Response("wrong build");
await assert.rejects(runDemo("hello"), /Unexpected demo build/);
globalThis.fetch = fetchDemo;

// A stuck worker must be terminated. The next run should still succeed.
const realWorker = globalThis.Worker;
let terminated = false;
globalThis.Worker = class {
  postMessage() {}
  terminate() { terminated = true; }
};
const hung = runDemo("hello");
await assert.rejects(runDemo("hello"), /already running/);
await assert.rejects(hung, /timed out/);
assert.ok(terminated);
globalThis.Worker = realWorker;
assert.equal(await runDemo("hello"), examples.hello.output);
console.log("Argument, download, build hash, concurrency and timeout checks passed.");

// Exercise the output cap independently of the page's smaller input cap.
// This direct worker test bypasses validation on the page.
await import("./public/demo-worker.js");
const bytes = await readFile(new URL("gate.wasm", directory));
for (const size of [4095, 4096]) {
  const name = "a".repeat(size);
  const argv = ["gate", name, "1", "1"].map(value => new TextEncoder().encode(value + "\0"));
  let result;
  globalThis.postMessage = value => { result = value; };
  await globalThis.onmessage({ data: { bytes, argv } });
  assert.equal(result, size === 4095 ? name + "\n" : null);
}
console.log("The WASI worker accepts 4 KiB and rejects larger output.");
