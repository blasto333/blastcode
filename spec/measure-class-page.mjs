// Optional integration with the reviewed offline page from Blasto PR #138.
// The operator chooses the build. A JSON plan can never select code or a URL.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { isDeepStrictEqual } from "node:util";
import { readJson, requireThat } from "./data.mjs";
import { validatePlan } from "./workflows.mjs";

const signature = {
  version: 4, operation: "room.check-in.v1", revision: 1,
  state: { guests: { min: 0, max: 5, unit: "guests" } },
  actions: { "check-in": {}, undo: {}, reset: {} },
  output: { min: 0, max: 5, unit: "seats" },
};

async function readDisplay(page) {
  await page.locator("#status").filter({ hasNotText: "Loading" }).waitFor({ state: "visible" });
  // Read both labels together. Playwright's visibility check alone accepts opacity zero.
  const display = await page.evaluate(() => {
    function label(selector) {
      const nodes = document.querySelectorAll(selector);
      const node = nodes[0];
      if (nodes.length !== 1 || !node.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return null;
      const box = node.getBoundingClientRect();
      return box.width && box.height ? node.innerText : null;
    }
    return { count: label("#count"), status: label("#status") };
  });
  const guests = /^([0-5]) of 5 checked in$/i.exec(display.count);
  const left = /^([0-5]) seats? left$/.exec(display.status);
  // Never turn an error, a loading message or an undecided full-room label into a number.
  requireThat(guests && left, "Missing numeric observation.");
  return { state: { guests: Number(guests[1]) }, actual: Number(left[1]) };
}

async function measure(browser, html, row) {
  const url = "http://127.0.0.1/";
  const page = await browser.newPage({ offline: true, serviceWorkers: "block" });
  page.setDefaultTimeout(3000);
  let failed = false;
  page.on("pageerror", () => { failed = true; });
  await page.route("**/*", route => {
    const request = route.request();
    if (request.url() === url && request.isNavigationRequest() && request.method() === "GET") {
      return route.fulfill({ contentType: "text/html; charset=utf-8", body: html });
    }
    failed = true;
    return route.abort();
  });
  try {
    await page.goto(url);
    const admit = page.getByRole("button", { name: "Check in one", exact: true });
    const undo = page.getByRole("button", { name: "Undo", exact: true });
    for (let i = 0; i < row.initial.guests; i++) await admit.click();
    const { state: initial, actual } = await readDisplay(page);
    requireThat(isDeepStrictEqual(initial, row.initial), "Could not establish starting state.");
    const steps = [];
    for (const { action, inputs } of row.steps) {
      if (action === "check-in") await admit.click();
      else if (action === "undo") await undo.click();
      else if (action === "reset") await page.reload();
      else throw new Error("Unsupported action.");
      steps.push({ action, inputs, ...await readDisplay(page) });
    }
    requireThat(!failed, "Page error or unexpected request.");
    return { id: row.id, initial, actual, steps };
  } finally {
    await page.close();
  }
}

async function run([planFile, build, ...extra]) {
  requireThat(planFile && build?.endsWith(".html") && !extra.length, "Expected plan and build.");
  const plan = readJson(planFile);
  validatePlan(plan);
  const { cases, ...header } = plan;
  requireThat(isDeepStrictEqual(header, signature), "Unsupported class plan.");
  const html = readFileSync(build);
  const { chromium } = createRequire(import.meta.url)("playwright");
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH });
  try {
    const results = [];
    for (const row of cases) results.push(await measure(browser, html, row));
    return { ...signature, target: "class-page", results };
  } finally {
    await browser.close();
  }
}

try {
  console.log(JSON.stringify(await run(process.argv.slice(2))));
} catch {
  console.error("Cannot measure class page. Check the plan, trusted offline build, Playwright, Chromium and numeric displays.");
  process.exitCode = 1;
}
