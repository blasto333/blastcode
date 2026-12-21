// Test the actual Blasto module offline. Only the static Wasm import and
// Cloudflare's request metadata and asset binding need stand-ins.
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import { checkSiteSpec } from "./spec/check.mjs";

const wasm = new URL("./generated/greeting/program.wasm", import.meta.url).href;
const hooks = registerHooks({
  load(url, context, next) {
    if (url !== wasm) return next(url, context);
    return {
      format: "module", shortCircuit: true,
      source: `import { readFileSync } from "node:fs";
        export default new WebAssembly.Module(readFileSync(new URL(import.meta.url)));`,
    };
  },
});
const { default: edge } = await import("./edge.mjs");
const { default: blasto } = await import("./generated/greeting/worker.mjs");
hooks.deregister();

const url = "https://example.test/api/greeting";
const greeting = hour => hour < 12 ? "Good morning" : hour < 18 ? "Good afternoon" : "Good evening";
for (let hour = 0; hour < 24; hour++) {
  const response = await blasto.fetch(new Request(url + "?hour=" + hour));
  assert.equal(response.status, 200);
  assert.deepEqual(await response.json(), { greeting: greeting(hour) });
}
for (const suffix of ["", "?hour=24", "?hour=-1", "?hour=1&hour=2"]) {
  assert.equal((await blasto.fetch(new Request(url + suffix))).status, 400);
}

// Only the Worker can provide the hour. A visitor cannot override the clock
// or make arbitrary request metadata appear in the response.
async function check(request, status) {
  const response = await edge.fetch(request, {});
  assert.equal(response.status, status);
  assert.match(response.headers.get("cache-control"), /\bno-store\b/);
  assert.equal(response.headers.get("x-content-type-options"), "nosniff");
  assert.equal(response.headers.get("set-cookie"), null);
  if (status === 405) assert.equal(response.headers.get("allow"), "GET");
  return response;
}

for (const [colo, expected] of [["IAD", "IAD"], ["ABCX", null], ["x7!", null], [undefined, null]]) {
  const request = new Request(url, { headers: { cookie: "example=private", "cf-ray": "sample-SFO" } });
  if (colo) request.cf = { colo, city: "Private" };
  const before = Date.now();
  const response = await check(request, 200);
  assert.match(response.headers.get("content-type"), /^application\/json/);
  const body = await response.json();
  const date = new Date(body.utc);
  assert.ok(before <= date.getTime() && date.getTime() <= Date.now());
  assert.deepEqual(body, { greeting: greeting(date.getUTCHours()), utc: date.toISOString(), colo: expected });
}
// Fixed request IDs are part of the site contract. Never fetch a URL from a spec.
const greetingRequests = [
  ["visit", 1, new Request(url), 200],
  ["override", 2, new Request(url + "?hour=12"), 400],
  ["post", 3, new Request(url, { method: "POST", body: "input" }), 405],
  ["head", 4, new Request(url, { method: "HEAD" }), 405],
];
const statuses = [];
for (const [id, request, input, status] of greetingRequests) {
  const response = await check(input, status);
  statuses.push({ id, inputs: { request }, actual: response.status });
}
export const greetingReport = checkSiteSpec("greeting", statuses);
// Node's Request constructor forbids GET bodies. Model one explicitly.
await check({ method: "GET", url, body: new ReadableStream() }, 400);

for (const [path, status] of [["/", 200], ["/missing", 404]]) {
  const request = new Request(new URL(path, url));
  const asset = new Response("static", { status });
  const ASSETS = { fetch(input) { assert.equal(input, request); return asset; } };
  assert.equal(await edge.fetch(request, { ASSETS }), asset);
}
console.log("Checked all 24 Blasto greetings, the public endpoint and static file fallback.");
