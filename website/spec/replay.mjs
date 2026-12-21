// Test tooling only. The reports come from the fixed local test programs.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { closeSync, mkdirSync, mkdtempSync, openSync, realpathSync, rmdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { checker } from "./check.mjs";

const specs = fileURLToPath(new URL(".", import.meta.url));
const root = realpathSync(join(specs, "../.."));

function saveFolder(path) {
  const dest = resolve(path);
  const parent = realpathSync(dirname(dest));
  const fromRoot = relative(root, parent);
  if (fromRoot !== ".." && !fromRoot.startsWith(".." + sep) && !isAbsolute(fromRoot)) {
    throw new Error("Choose a new folder outside the checkout.");
  }
  const folder = join(parent, basename(dest));
  mkdirSync(folder, { mode: 0o700 });
  return folder;
}

function saveReports(reports, output) {
  const folder = saveFolder(output);
  const created = [];
  try {
    for (const [name, data] of reports) {
      const path = join(folder, name);
      const fd = openSync(path, "wx", 0o600);
      created.push(path);
      try {
        writeFileSync(fd, data);
      } finally {
        closeSync(fd);
      }
    }
  } catch (error) {
    for (const path of created) rmSync(path, { force: true });
    rmdirSync(folder);
    throw error;
  }
}

export function saveCart(cart, output) {
  saveReports([["cart-results.json", cart]], output);
}

const targets = ["blasto-native", "blasto-wasi"];

export function replay(cart, greeting, output, extra) {
  const tour = extra && Object.hasOwn(extra, "tourReports");
  if (tour && ("growthReports" in extra || "tableReports" in extra)) {
    throw new Error("Choose the tour or the restaurant.");
  }
  const reports = [["cart-results.json", cart], ["greeting-results.json", greeting]];
  if (tour) {
    for (const target of targets) reports.push(["tour-" + target + ".json", extra.tourReports[target]]);
  } else if (extra) {
    const { growthReports, tableReports } = extra;
    for (const target of targets) {
      reports.push([target + "-reserve.json", growthReports[target].reserve],
        [target + "-build.json", growthReports[target].build], [target + ".json", tableReports[target]]);
    }
  }

  const dir = mkdtempSync(join(tmpdir(), "blasto-feature-"));
  try {
    for (const [name, data] of reports) writeFileSync(join(dir, name), data, { flag: "wx", mode: 0o600 });
    function check(target) {
      const args = ["spec", "check"];
      function add(spec, file, platform) {
        if (args.length > 2) args.push("--also");
        args.push(join(specs, spec + ".json"), "--results", join(dir, file), "--target", platform);
      }
      add("cart", "cart-results.json", "blasto-browser");
      add("greeting", "greeting-results.json", "blasto-worker");
      const expected = [4, 4];
      if (tour) {
        add("tour", "tour-" + target + ".json", target);
        expected.push(3);
      } else if (target) {
        add("growth-reserve", target + "-reserve.json", target);
        add("growth-build", target + "-build.json", target);
        add("steakhouse", target + ".json", target);
        expected.push(4, 4, 3);
      }
      const result = JSON.parse(execFileSync(checker, args, { encoding: "utf8" }));
      assert.equal(result.state, "examples-match");
      assert.deepEqual(result.checks.map(check => check.passed.length), expected);
      return result;
    }
    // Keep both runs distinct. They share the same browser and Worker results.
    const result = extra ? targets.map(check) : check();
    if (output !== undefined) saveReports(reports, output);
    return result;
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
