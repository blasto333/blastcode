// Exercise the same restricted WebAssembly host used by the example buttons.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Worker } from "node:worker_threads";
import { runDemo } from "./public/runner.js";

// Adapt Node worker_threads to the browser's dedicated worker interface.
globalThis.Worker = class extends Worker {
  constructor(url, options) {
    assert.equal(options.credentials, "omit");
    const slug = ["hello", "gate", "cart"].find(name =>
      url.href === new URL("./public/demos/workers/" + name + ".js", import.meta.url).href);
    assert.ok(slug);
    super(new URL("./test-worker.mjs", import.meta.url), { workerData: slug });
    this.on("message", data => this.onmessage({ data }));
    this.on("error", error => this.onerror(error));
  }
};

const directory = new URL("./public/demos/", import.meta.url);
const examples = JSON.parse(await readFile(new URL("index.json", directory), "utf8"));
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
console.log("Argument, concurrency and timeout checks passed.");

// Even a caller bypassing the page cannot supply code or change the build.
const { default: hashes } = await import("./public/demos/hashes.js");
await import("./public/demos/workers/gate.js");
const input = name => ["gate", name, "1", "1"].map(value => new TextEncoder().encode(value + "\0"));
async function send(data) {
  let result;
  globalThis.postMessage = value => { result = value; };
  await globalThis.onmessage({ data });
  return result;
}
const message = { expected: hashes.gate, argv: input("Alex") };
assert.equal(await send({ ...message, expected: hashes.hello }), null);
const bytes = await readFile(new URL("hello.wasm", directory));
assert.equal(await send({ ...message, bytes }), null);
assert.equal(await send(message), "Alex\n");
// Exercise the output cap independently of the page's smaller input cap.
for (const size of [4095, 4096]) {
  const name = "a".repeat(size);
  const result = await send({ expected: hashes.gate, argv: input(name) });
  assert.equal(result, size === 4095 ? name + "\n" : null);
}
console.log("The worker rejects supplied code, mismatched builds and output over 4 KiB.");
