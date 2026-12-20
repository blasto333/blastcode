// Check the deployed bytes against this build without executing remote scripts.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";

const origin = "https://blasto.dev/";
const assets = [
  "cloudflare/index.html", "cloudflare/guide.css", "cloudflare/guide.js",
  "index.html", "app.js", "styles.css", "runner.js", "mark.svg", "stack.svg",
  "blasto.mp4", "blasto-film.jpg", "blasto-banner.png", "blasto-social.png", "blasto-repair.png", "walkthrough.css", "walkthrough.js",
  "fonts/inter.woff2", "fonts/space-grotesk.woff2", "demos/index.json", "demos/hashes.js",
  "contact/index.html", "contact/contact.css",
  "docs/index.html", "docs/docs.js", "docs/docs.css", "llms.txt", "llms-full.txt", "llms-short.txt",
  "llms-text.txt", "llms-read.txt", "llms-examples.txt",
  "docs/language.md", "docs/quickstart.md", "docs/syntax.md", "docs/cli.md", "docs/repair.md",
  "docs/fix.md", "docs/connect.md", "docs/generation.md", "docs/migration.md", "docs/worker.md",
  "docs/documentation.md", "docs/web.md", "docs/sdk.md", "docs/routes.json", "docs/builtins.json", "docs/blasto.ebnf", "docs/syntax-v2.json", "docs/tickets.md", "docs/tickets.json",
  "docs/explore.md", "docs/example-tests.md", "docs/change-review.md", "docs/error-help.md",
  "demos/workers/hello.js", "demos/workers/gate.js", "demos/workers/cart.js",
  "demos/hello.wasm", "demos/gate.wasm", "demos/cart.wasm", "404.html"
];
async function verify(file) {
  const path = file === "404.html" ? "missing-page" : file.replace(/index\.html$/, "");
  const result = await fetch(origin + path, { redirect: "error", signal: AbortSignal.timeout(12000) });
  assert.equal(result.status, file === "404.html" ? 404 : 200, file + " status");
  const policy = result.headers.get("content-security-policy") || "";
  if (!path) {
    assert.match(policy, /worker-src 'self'/);
    assert.match(policy, /media-src 'self'/);
    assert.doesNotMatch(policy, /wasm-unsafe-eval/);
  }
  if (file.startsWith("demos/workers/")) {
    assert.match(policy, /script-src 'wasm-unsafe-eval'/);
    assert.match(policy, /connect-src 'none'/);
    assert.match(policy, /worker-src 'none'/);
  }
  if (file.endsWith(".mp4")) assert.match(result.headers.get("content-type") || "", /^video\/mp4/);
  if (file.endsWith(".jpg")) assert.match(result.headers.get("content-type") || "", /^image\/jpeg/);
  if (file.endsWith(".wasm")) assert.match(result.headers.get("content-type") || "", /^application\/wasm/);
  const bytes = await readFile(new URL("public/" + file, import.meta.url));
  assert.ok(bytes.equals(Buffer.from(await result.arrayBuffer())), file + " differs from the tested build");
}

async function verifyGreeting() {
  const result = await fetch(origin + "api/greeting", {
    redirect: "error", signal: AbortSignal.timeout(12000),
  });
  assert.equal(result.status, 200);
  assert.match(result.headers.get("content-type") || "", /^application\/json/);
  assert.match(result.headers.get("cache-control") || "", /no-store/);
  const data = await result.json();
  assert.deepEqual(Object.keys(data).sort(), ["colo", "greeting", "utc"]);
  const date = new Date(data.utc);
  assert.ok(Math.abs(date.getTime() - Date.now()) < 60000, "Expected a fresh server time");
  const hour = date.getUTCHours();
  assert.equal(data.greeting, hour < 12 ? "Good morning" : hour < 18 ? "Good afternoon" : "Good evening");
  assert.ok(data.colo === null || /^[A-Z]{3}$/.test(data.colo));
}

for (let attempt = 1; ; attempt++) {
  try {
    await verifyGreeting();
    await Promise.all(assets.map(verify));
    console.log("Verified the greeting, HTTPS, CSP, 404 and " + assets.length + " assets at " + origin);
    break;
  } catch (error) {
    if (attempt >= 20) throw error;
    console.log("Waiting for DNS, TLS or asset propagation.", error.cause?.code || error.message);
    await delay(15000);
  }
}
