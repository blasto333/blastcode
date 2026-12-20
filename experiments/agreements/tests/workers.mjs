// Run both builds in separate local Cloudflare runtimes. Never reuse a dev server.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { withWorker } from "./local-worker.mjs";

const wrangler = process.argv[2];
if (!wrangler || process.argv.length !== 3) {
  throw new Error("Usage: node experiments/agreements/tests/workers.mjs PATH_TO_WRANGLER");
}
const site = "experiments/agreements/site";

async function check(config, ...flags) {
  await withWorker(wrangler, site + "/" + config, async (url, signal, monitor) => {
    const response = await monitor(fetch(url + "/api/preferred", {
      redirect: "error", signal: AbortSignal.any([signal, AbortSignal.timeout(10000)]),
    }));
    assert.equal(response.status, 200);
    assert.deepEqual(await monitor(response.json()), { choice: "bike" });
    const tests = spawn(process.execPath, [site + "/test.mjs", url, ...flags], { stdio: "inherit" });
    try {
      const [code] = await monitor(once(tests, "exit"));
      assert.equal(code, 0, config + " local checks failed");
    } finally {
      tests.kill("SIGKILL");
    }
  });
}

await check("wrangler.jsonc");
await check("dynamic.jsonc", "dynamic");
