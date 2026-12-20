// Offline only. Even an accidental refresh without an injected fetch must fail.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";

const original = globalThis.fetch;
let attempts = 0;
globalThis.fetch = () => { attempts++; throw Error("Unexpected request"); };
try {
  const { catalog, refresh } = await import("../knowledge.mjs");
  const needs = ["database", "http", "objects", "queue", "schedule", "secret"];
  for (const [provider, host] of [["aws", "docs.aws.amazon.com"], ["cloudflare", "developers.cloudflare.com"]]) {
    const pages = catalog.filter(page => page.provider === provider);
    assert.deepEqual(pages.map(page => page.need).sort(), needs);
    assert.ok(pages.every(page => page.url.startsWith("https://" + host + "/") && page.service && page.summary));
  }
  assert.ok(Object.isFrozen(catalog) && catalog.every(Object.isFrozen));
  const [page] = catalog;
  for (const selection of [null, {}, [page, page], [page, null], [page, { url: "http://localhost" }],
    [{ url: page.url + "other/" }], [{ url: page.url + "?debug" }], [{ url: page.url.replace("https:", "http:") }]]) {
    await assert.rejects(refresh(selection));
  }
  assert.deepEqual(await refresh([]), []);

  const html = "<html><title>Run HTTP\n  handlers</title><body>omitted</body></html>";
  const reply = (body, type = "text/html", status = 200) =>
    new Response(body, { status, headers: { "Content-Type": type } });
  const visited = [];
  const results = await refresh(undefined, async (url, options) => {
    visited.push(url);
    assert.equal(options.method, "GET");
    assert.equal(options.credentials, "omit");
    assert.equal(options.redirect, "error");
    assert.ok(options.signal instanceof AbortSignal);
    return reply(html, "text/html; charset=UTF-8");
  });
  assert.deepEqual(visited, catalog.map(item => item.url));
  assert.equal(results.length, 12);
  for (const item of results) {
    assert.deepEqual(item, {
      url: item.url, checkedAt: new Date(item.checkedAt).toISOString(), status: "reachable",
      digest: createHash("sha256").update(html).digest("hex"), excerpt: "Run HTTP handlers",
    });
  }
  for (const fetchPage of [
    () => { throw Error("Private connection details"); },
    () => reply(html, "application/json"), () => reply(html, "text/html", 503),
    () => Response.redirect("https://example.org"), () => reply(""),
    () => reply("x".repeat(1024 * 1024 + 1)), () => reply(Uint8Array.of(255)),
  ]) {
    const [item] = await refresh([page], fetchPage);
    assert.deepEqual(item, { url: page.url, checkedAt: item.checkedAt, status: "unavailable" });
  }
  for (const text of ["<script>bad</script>", "a".repeat(161), "&#x41;", "a\u202eb"]) {
    const [item] = await refresh([page], () => reply("<title>" + text + "</title>"));
    assert.equal(item.status, "reachable");
    assert.ok(!("excerpt" in item));
  }
  assert.equal(attempts, 0);
  console.log("Provider catalog and offline snapshot checks passed.");
} finally {
  globalThis.fetch = original;
}
