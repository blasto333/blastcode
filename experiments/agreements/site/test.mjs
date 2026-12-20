// Test the local Cloudflare runtime. Run after building the experimental site.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:8855");
const mode = process.argv[3] ?? "static";
assert.ok(mode === "static" || mode === "dynamic");
const dynamic = mode === "dynamic";
assert.equal(origin.protocol, "http:");
assert.equal(origin.hostname, "127.0.0.1");
assert.equal(origin.href, origin.origin + "/");

async function get(path, expected = 200, method = "GET") {
  const reply = await fetch(new URL(path, origin), {
    method, redirect: "error", signal: AbortSignal.timeout(10000),
  });
  assert.equal(reply.status, expected, method + " " + path + " returned " + reply.status);
  return reply;
}

async function api(path, expected = 200, method = "GET") {
  const response = await get(path, expected, method);
  assert.equal(response.headers.get("x-blasto-render"), null);
  assert.match(response.headers.get("content-type"), /^application\/json/);
  assert.match(response.headers.get("cache-control"), /\bno-store\b/);
  assert.equal(response.headers.get("x-content-type-options"), "nosniff");
  if (expected === 405) assert.equal(response.headers.get("allow"), "GET");
  return response.json();
}

const publicDir = new URL("../generated/public/", import.meta.url);
const pages = ["/", "/docs/", "/cloudflare/", "/contact/", "/delivery/", "/missing-page"];
if (dynamic) pages.push("/404.html");
for (const path of pages) {
  const missing = !path.endsWith("/");
  const file = missing ? "404.html" : path.slice(1) + "index.html";
  const expected = readFileSync(new URL(file, publicDir));
  for (const method of ["GET", "HEAD"]) {
    const page = await get(path, missing ? 404 : 200, method);
    assert.equal(page.headers.get("x-blasto-render"), dynamic ? "wasm" : null, path);
    if (dynamic) assert.equal(page.headers.get("cache-control"), "no-store");
    assert.match(page.headers.get("content-type"), /^text\/html/);
    assert.match(page.headers.get("content-security-policy"), /script-src 'self'/);
    assert.match(page.headers.get("content-security-policy"), /frame-ancestors 'none'/);
    assert.equal(page.headers.get("x-content-type-options"), "nosniff");
    assert.equal(page.headers.get("referrer-policy"), "strict-origin-when-cross-origin");
    assert.equal(page.headers.get("set-cookie"), null);
    const bytes = Buffer.from(await page.arrayBuffer());
    assert.ok(bytes.equals(method === "HEAD" ? Buffer.alloc(0) : expected), method + " " + path);
  }
}
if (dynamic) {
  const bad = await get("/delivery/", 405, "POST");
  assert.equal(bad.headers.get("allow"), "GET, HEAD");
  const extra = await get("/delivery/?choice=3&program=untrusted");
  assert.equal(extra.headers.get("x-blasto-render"), "wasm");
  const bytes = Buffer.from(await extra.arrayBuffer());
  assert.ok(bytes.equals(readFileSync(new URL("delivery/index.html", publicDir))));
}
const greeting = await api("/api/greeting");
assert.match(greeting.greeting, /^Good (morning|afternoon|evening)$/);
await api("/api/greeting?hour=5", 400);

const page = await get("/delivery/");
assert.match(page.headers.get("content-type"), /^text\/html/);
assert.match(page.headers.get("content-security-policy"), /script-src 'self'/);
const html = await page.text();
assert.ok(html.includes('src="/delivery/delivery.js"'));
assert.ok(html.includes('href="/delivery/delivery.css"'));
assert.ok(html.includes("Leave Rush out of the review"));
assert.ok(html.includes("<strong>$10.01</strong>") && html.includes("<strong>500 more prices</strong>"));
for (const asset of ["delivery.js", "delivery.css"]) {
  const served = await get("/delivery/" + asset);
  assert.equal(served.headers.get("x-blasto-render"), null);
  assert.equal(await served.text(), readFileSync(new URL(asset, import.meta.url), "utf8"));
}

// A change in quote order or terms must never silently relabel a choice.
const sample = JSON.parse(readFileSync(new URL("../examples/shipping/case.json", import.meta.url), "utf8"));
assert.deepEqual(sample.facts, { promised_day: 5, budget_cents: 1500, limit_cents: 1000, fragile: true });
const buttons = [...html.matchAll(/<button type="button" value="(\d+)" data-id="(\w+)" disabled>([\s\S]+?)<\/button>/g)];
assert.deepEqual(buttons.map(match => match[2]), Object.keys(sample.options));
const verdicts = { bike: "allowed", van: "allowed", rush: "needs_approval", cheap: "rejected" };
assert.deepEqual(Object.keys(sample.options), Object.keys(verdicts));
for (const [index, [, value, id, button]] of buttons.entries()) {
  assert.equal(value, String(index));
  const quote = sample.options[id];
  const price = (quote.price_cents / 100).toFixed(quote.price_cents % 100 ? 2 : 0);
  assert.ok(button.includes("<strong>" + id[0].toUpperCase() + id.slice(1) + "</strong>"));
  assert.ok(button.includes("<span>$" + price + "</span>"));
  assert.ok(button.includes(`Day ${quote.arrival_day} · ${quote.insured ? "Insured" : "Uninsured"} · ${quote.carbon_g} g CO₂`));
  assert.deepEqual(await api("/api/decision?choice=" + index), { status: verdicts[id] });
}
assert.deepEqual(await api("/api/preferred"), { choice: "bike" });
for (const query of ["", "?choice=-1", "?choice=4", "?choice=4294967296", "?choice=%31",
  "?choice=1&choice=0", "?choice=0&price=0", "?choice=1.5", "?choice=rush"]) {
  await api("/api/decision" + query, 400);
}
await api("/api/preferred?choice=1", 400);
await api("/api/decision?choice=0", 405, "POST");
await api("/api/preferred", 405, "POST");
for (const path of ["/generated/shipping/program.wasm", "/home.wasm", "/invoke.mjs", "/headers.json"]) {
  await get(path, 404);
}
console.log(mode, "pages match the native build. Shipping, bad inputs, security headers, HEAD, 404 and greeting passed.");
