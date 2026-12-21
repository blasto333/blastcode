// The docs suite checks the save path even without a local WebAssembly build.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { replay } from "./spec/replay.mjs";

const sample = name => readFileSync(new URL("../spec/website/" + name + "-results.json", import.meta.url), "utf8");
const cart = sample("cart");
const greeting = sample("greeting");
const dir = mkdtempSync(join(tmpdir(), "blasto-replay-"));
try {
  const output = join(dir, "reports");
  const wrong = JSON.parse(cart);
  wrong.results[0].actual++;
  assert.throws(() => replay(JSON.stringify(wrong), greeting, output), { status: 4 });
  assert.throws(() => replay(greeting, cart, output), { status: 1 });
  assert.equal(existsSync(output), false);
  const link = join(dir, "public");
  symlinkSync(fileURLToPath(new URL("./public", import.meta.url)), link, "junction");
  assert.throws(() => replay(cart, greeting, join(link, "results")), /outside the checkout/);
  assert.deepEqual(replay(cart, greeting), replay(cart, greeting, output));
  assert.throws(() => replay(cart, greeting, output), { code: "EEXIST" });
  assert.deepEqual(readdirSync(output).sort(), ["cart-results.json", "greeting-results.json"]);
  assert.equal(readFileSync(join(output, "cart-results.json"), "utf8"), cart);
  assert.equal(readFileSync(join(output, "greeting-results.json"), "utf8"), greeting);

  // The full site build has both local programs. Running docs alone needs neither.
  if (existsSync(new URL("./generated/greeting/program.wasm", import.meta.url)) &&
      existsSync(new URL("./public/demos/cart.wasm", import.meta.url))) {
    const fresh = join(dir, "fresh");
    const command = fileURLToPath(new URL("./test-feature.mjs", import.meta.url));
    execFileSync(process.execPath, [command, "--save", fresh]);
    for (const [name, expected] of [["cart", cart], ["greeting", greeting]]) {
      const data = readFileSync(join(fresh, name + "-results.json"), "utf8");
      assert.deepEqual(JSON.parse(data), JSON.parse(expected));
    }
  }
} finally {
  rmSync(dir, { recursive: true, force: true });
}
