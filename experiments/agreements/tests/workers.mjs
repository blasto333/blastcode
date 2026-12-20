// Run both builds in separate local Cloudflare runtimes. Never reuse a dev server.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { createInterface } from "node:readline";
import { setTimeout as wait } from "node:timers/promises";
import { stripVTControlCharacters } from "node:util";

const wrangler = process.argv[2];
if (!wrangler || process.argv.length !== 3) {
  throw new Error("Usage: node experiments/agreements/tests/workers.mjs PATH_TO_WRANGLER");
}
const site = "experiments/agreements/site";
const grouped = process.platform !== "win32";

// Wrangler spawns workerd. Stop the entire local process group on Linux and macOS.
function stop(worker, signal) {
  if (!worker.pid) return;
  if (!grouped) return worker.kill(signal);
  try {
    process.kill(-worker.pid, signal);
  } catch (error) {
    if (error.code !== "ESRCH") throw error;
  }
}

async function check(config, ...flags) {
  console.log("Testing " + config);
  const worker = spawn(wrangler, [
    "dev", "--local", "--ip", "127.0.0.1", "--port", "0", "--config", site + "/" + config,
  ], {
    detached: grouped,
    stdio: ["ignore", "pipe", "inherit"],
    env: { ...process.env, WRANGLER_SEND_METRICS: "false", WRANGLER_HIDE_BANNER: "true" },
  });
  const exited = once(worker, "exit");
  const failed = exited.then(([code, signal]) => {
    throw new Error("Wrangler stopped unexpectedly (" + (signal ?? code) + ")");
  });
  const lines = createInterface({ input: worker.stdout });
  const ready = new Promise(resolve => {
    lines.on("line", line => {
      const text = stripVTControlCharacters(line);
      const match = /Ready on (http:\/\/127\.0\.0\.1:[1-9]\d{0,4})\/?\s*$/.exec(text);
      if (match) resolve(match[1]);
      if (!text.includes("[wrangler:info]")) console.log(text);
    });
  });
  const controller = new AbortController();
  const interrupt = () => controller.abort(new Error("Worker test interrupted"));
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", interrupt);
  const deadline = setTimeout(() => controller.abort(new Error("Worker test timed out")), 90000);
  const { signal } = controller;
  const cancelled = new Promise((_, reject) => {
    signal.addEventListener("abort", () => reject(signal.reason), { once: true });
  });
  const monitor = operation => Promise.race([operation, failed, cancelled]);
  let tests;
  try {
    // The OS picks the port. Only trust the address printed by this child.
    const url = await monitor(ready);
    const response = await monitor(fetch(url + "/api/preferred", {
      redirect: "error", signal: AbortSignal.any([signal, AbortSignal.timeout(10000)]),
    }));
    assert.equal(response.status, 200);
    assert.deepEqual(await monitor(response.json()), { choice: "bike" });
    tests = spawn(process.execPath, [site + "/test.mjs", url, ...flags], { stdio: "inherit" });
    const [code] = await monitor(once(tests, "exit"));
    assert.equal(code, 0, config + " local checks failed");
  } finally {
    clearTimeout(deadline);
    process.off("SIGINT", interrupt);
    process.off("SIGTERM", interrupt);
    lines.close();
    tests?.kill("SIGKILL");
    stop(worker, "SIGTERM");
    await Promise.race([exited.catch(() => {}), wait(2000, undefined, { ref: false })]);
    stop(worker, "SIGKILL");
  }
}

await check("wrangler.jsonc");
await check("dynamic.jsonc", "dynamic");
