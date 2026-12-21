// Optional local browser test. Only fixed website assets can answer requests.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { checkSiteSpec } from "./spec/check.mjs";
import { saveCart } from "./spec/replay.mjs";

const args = process.argv.slice(2);
if (args.length && (args.length !== 2 || args[0] !== "--save" || !args[1].trim() || args[1].startsWith("-"))) {
  console.error("Usage: node website/test-cart-browser.mjs [--save NEW_FOLDER]");
  process.exit(1);
}
const { chromium } = createRequire(import.meta.url)("playwright");
const origin = "https://blasto.test";
const worker = "demos/workers/cart.js";
const asset = path => readFileSync(new URL("./public/" + path, import.meta.url));
const files = new Map([
  "index.html", "app.js", "runner.js", "walkthrough.js", "styles.css", "walkthrough.css",
  "mark.svg", "fonts/space-grotesk.woff2", "fonts/inter.woff2", "blasto-film.jpg",
  "vibe/dinner.jpg", "demos/index.json", "demos/hashes.js", worker,
].map(path => [origin + "/" + (path === "index.html" ? "" : path), asset(path)]));

// The browser receives the checked-in host with one fixed WebAssembly payload.
const hashes = {};
for (const name of ["hello", "gate", "cart"]) {
  const bytes = asset("demos/" + name + ".wasm");
  hashes[name] = createHash("sha256").update(bytes).digest("base64");
  if (name === "cart") {
    const host = readFileSync(new URL("./demo-worker.js", import.meta.url), "utf8");
    assert.ok(files.get(origin + "/" + worker).equals(
      Buffer.from('const programBase64 = "' + bytes.toString("base64") + '";\n' + host)));
  }
}
assert.equal(files.get(origin + "/demos/hashes.js").toString(),
  "export default Object.freeze(" + JSON.stringify(hashes) + ");\n");
const policies = asset("_headers").toString().split("\n")
  .filter(line => line.trim().startsWith("Content-Security-Policy:"))
  .map(line => line.split("Policy: ")[1]);
assert.equal(policies.length, 2);

async function measure(browser, width, height) {
  const context = await browser.newContext({ viewport: { width, height }, serviceWorkers: "block" });
  try {
    const first = Promise.withResolvers();
    const hold = Promise.withResolvers();
    let blocked = 0, errors = 0, workers = 0;
    const cartURL = origin + "/" + worker;
    await context.route("**/*", async route => {
      const url = route.request().url();
      if (!files.has(url) || route.request().method() !== "GET") {
        blocked++;
        await route.abort();
        return;
      }
      if (url === cartURL) {
        first.resolve();
        await hold.promise;
      }
      const type = url === origin + "/" ? "text/html" : url.endsWith(".js") ? "text/javascript"
        : url.endsWith(".json") ? "application/json" : url.endsWith(".css") ? "text/css"
        : url.endsWith(".woff2") ? "font/woff2" : url.endsWith(".svg") ? "image/svg+xml" : "image/jpeg";
      await route.fulfill({ body: files.get(url), contentType: type,
        headers: { "Content-Security-Policy": policies[url === cartURL ? 1 : 0] } });
    });
    const page = await context.newPage();
    page.setDefaultTimeout(7000);
    page.on("worker", w => { if (w.url() === cartURL) workers++; });
    page.on("pageerror", () => errors++);
    await page.goto(origin + "/");
    const price = page.locator("#cart-price");
    const quantity = page.locator("#cart-quantity");
    const run = page.locator("#run");
    const result = page.locator("#result");
    await page.locator("#run:enabled").waitFor();
    await page.locator("[data-file=cart]").click();

    async function total() {
      await run.click();
      await page.locator("#result.done").waitFor();
      const text = await result.textContent();
      assert.match(text, /^(0|[1-9]\d*)\n$/);
      return Number(text);
    }

    // Hold the first worker until the price changes. Its old answer must not appear.
    // Observe the real first reply. A timeout would also leave the prompt unchanged.
    await page.evaluate(() => {
      const NativeWorker = window.Worker;
      window.Worker = class extends NativeWorker {
        constructor(...args) {
          super(...args);
          window.Worker = NativeWorker;
          this.addEventListener("message", event => { window.firstReply = event.data; }, { once: true });
        }
      };
    });
    await price.fill("5");
    await quantity.fill("3");
    const timer = setTimeout(() => first.reject(new Error("Missing cart worker")), 7000);
    try {
      await Promise.all([first.promise, run.click()]);
      await price.fill("7");
      assert.ok(await run.isDisabled());
    } finally {
      clearTimeout(timer);
      hold.resolve();
    }
    await page.locator("#run:enabled").waitFor();
    assert.equal(await page.evaluate(() => window.firstReply), "15\n");
    assert.equal(await result.textContent(), "Press Run to start.");
    assert.equal(await total(), 21);

    const results = [];
    for (const [id, dollars, count] of [
      ["three", 5, 3], ["empty", 5, 0], ["free", 0, 3], ["four", 7, 4],
    ]) {
      await price.fill(String(dollars));
      await quantity.fill(String(count));
      const inputs = { price: Number(await price.inputValue()), quantity: Number(await quantity.inputValue()) };
      results.push({ id, inputs, actual: await total() });
    }
    assert.equal(workers, 6);
    assert.equal(errors, 0);
    assert.equal(blocked, 0);
    console.log(width + "px", results.map(row => row.actual), "Edit during Run passed.");
    return checkSiteSpec("cart", results);
  } finally {
    await context.close();
  }
}

const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH });
try {
  const desktop = await measure(browser, 1280, 800);
  const phone = await measure(browser, 390, 844);
  assert.equal(phone, desktop);
  if (args.length) saveCart(desktop, args[1]);
} finally {
  await browser.close();
}
