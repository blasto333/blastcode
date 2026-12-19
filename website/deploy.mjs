// Use the single-domain API. Wrangler's noninteractive route update can replace
// other DNS records or Worker bindings when a custom domain conflicts.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync, unlinkSync } from "node:fs";
import { fileURLToPath } from "node:url";

const hostname = "blasto.dev";
const service = "blasto-dev";
const config = JSON.parse(readFileSync(new URL("wrangler.jsonc", import.meta.url)));
assert.equal(config.name, service);
assert.deepEqual(config.routes, [{ pattern: hostname, custom_domain: true }]);
assert.equal(config.workers_dev, false);
assert.equal(config.preview_urls, false);
assert.equal(config.main, "edge.mjs");
assert.deepEqual(config.assets, {
  directory: "./public", binding: "ASSETS",
  run_worker_first: ["/api/greeting"], not_found_handling: "404-page",
});

const token = process.env.CLOUDFLARE_API_TOKEN;
assert.ok(token, "Save CLOUDFLARE_API_TOKEN in GitHub Actions secrets.");
async function api(path, label, body) {
  const res = await fetch("https://api.cloudflare.com/client/v4" + path, {
    method: body ? "PUT" : "GET",
    redirect: "error",
    headers: { Authorization: "Bearer " + token, "Content-Type": "application/json" },
    body: body ? JSON.stringify(body) : undefined,
    signal: AbortSignal.timeout(30000)
  });
  const data = await res.json();
  if (!res.ok || !data.success) {
    const codes = (data.errors || []).map(e => e.code).join(", ");
    throw new Error(label + " failed (HTTP " + res.status + ", Cloudflare " + codes + ")");
  }
  if (data.result_info?.total_pages > 1) throw new Error(label + " requires reviewing multiple pages.");
  return data.result;
}

const zones = await api("/zones?name=" + hostname, "Zone lookup");
assert.equal(zones.length, 1, "The token must see the blasto.dev zone.");
const [zone] = zones;
assert.equal(zone.name, hostname);
assert.equal(zone.status, "active");
const account = zone.account.id;
assert.ok(/^[a-f0-9]{32}$/.test(account) && /^[a-f0-9]{32}$/.test(zone.id));
console.log("::add-mask::" + account);
console.log("::add-mask::" + zone.id);
const workers = "/accounts/" + account + "/workers";
const zonePath = "/zones/" + zone.id;
const domains = await api(workers + "/domains?hostname=" + hostname, "Custom domain check");
const attached = domains.some(d => d.hostname === hostname && d.service === service && d.zone_id === zone.id);
if (domains.length && !attached) throw new Error("The domain belongs to another Worker.");
const routes = await api(zonePath + "/workers/routes", "Worker routes check");
for (const { pattern } of routes) {
  const host = pattern.replace(/^https?:\/\//i, "").split("/")[0].toLowerCase();
  if (host === hostname || (host.startsWith("*") && hostname.endsWith(host.slice(1)))) {
    throw new Error("Review the existing Worker route on the apex before deployment.");
  }
}
if (!attached) {
  const records = await api(zonePath + "/dns_records?name=" + hostname, "DNS check");
  if (records.some(r => ["A", "AAAA", "CNAME"].includes(r.type))) {
    throw new Error("Existing apex DNS records must be reviewed before deploying.");
  }
  const scripts = await api(workers + "/scripts", "Worker name check");
  if (scripts.some(script => script.id === service)) {
    throw new Error("Review the existing blasto-dev Worker before attaching the domain.");
  }
}

console.log("Cloudflare zone and routing checks passed.");
delete config.routes;
const temporary = fileURLToPath(new URL(".deploy-" + process.pid + ".json", import.meta.url));
writeFileSync(temporary, JSON.stringify(config), { flag: "wx" });
try {
  execFileSync("wrangler", ["deploy", "--config", temporary], {
    env: { ...process.env, CLOUDFLARE_ACCOUNT_ID: account },
    stdio: "inherit"
  });
} finally {
  unlinkSync(temporary);
}
if (!attached) {
  const domain = await api(workers + "/domains", "Custom domain registration", {
    hostname, service, environment: "production", zone_id: zone.id
  });
  assert.ok(domain.hostname === hostname && domain.service === service, "Unexpected domain binding.");
}
console.log("Bound https://blasto.dev to blasto-dev.");
