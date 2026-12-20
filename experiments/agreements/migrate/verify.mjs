// Only called on explicit --verify, after conversion from user-selected files.
// Work from the generated string in memory. Never run a path from a report.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const ui = fileURLToPath(new URL("./ui/", import.meta.url));
const wasi = fileURLToPath(new URL("../../../tests/wasi.mjs", import.meta.url));
const config = {
  name: "blasto-migration-preview",
  main: "worker/worker.mjs",
  compatibility_date: "2025-09-01",
  workers_dev: false,
  preview_urls: false,
  dev: { ip: "127.0.0.1", port: 8857 },
  assets: { directory: "public", run_worker_first: ["/calculate"] },
};

export function verify(cli, out, code, data) {
  const stage = mkdtempSync(join(out, ".verify-"));
  const run = (cmd, ...args) => execFileSync(cmd, args, {
    cwd: stage, timeout: 90000, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"],
  });
  const blasto = (...args) => run(cli, ...args);
  try {
    writeFileSync(join(stage, "app.blasto"), code, { mode: 0o600, flag: "wx" });
    for (const target of [[], ["--target", "wasm32-wasip1"]]) {
      const tests = JSON.parse(blasto("test", "app.blasto", "--json", ...target));
      if (tests.ok !== true || tests.tests !== data.cases.length) throw Error("Missing observation checks");
      blasto("test", join(ui, "page.blasto"), ...target);
    }
    blasto("build", "app.blasto", "--release", "-o", "app");
    blasto("build", "app.blasto", "--release", "--target", "wasm32-wasip1", "-o", "app.wasm");
    blasto("build", "app.blasto", "--release", "--emit=worker", "-o", "worker");
    const routes = JSON.parse(readFileSync(join(stage, "worker/routes.json"), "utf8"));
    if (routes.length !== 1 || routes[0].path !== "/calculate" || routes[0].field !== "result" ||
        routes[0].params.map(field => field.name).join() !== data.inputs.join()) throw Error("Unexpected routes");
    for (const row of data.cases) {
      const values = row.values.map(String);
      const expect = String(row.expected) + "\n";
      const portable = (name, ...prefix) => run(process.execPath, "--no-warnings", wasi, name, ...prefix, ...values);
      if (run(join(stage, "app"), ...values) !== expect || portable("app.wasm") !== expect ||
          portable("worker/program.wasm", "0") !== expect) throw Error("Output disagrees with example");
    }
    const html = blasto("run", join(ui, "page.blasto"), "--", data.name,
      ...data.inputs, ...Array(4 - data.inputs.length).fill(""));
    const assets = join(stage, "public");
    mkdirSync(assets);
    writeFileSync(join(assets, "index.html"), html);
    for (const file of ["style.css", "app.js", "_headers"]) copyFileSync(join(ui, file), join(assets, file));
    writeFileSync(join(stage, "wrangler.jsonc"), JSON.stringify(config, null, 2) + "\n");
    renameSync(stage, join(out, "preview"));
  } catch {
    throw new Error("Verification failed. Run blasto test on app.blasto locally and compare the original behavior. No preview built.");
  } finally {
    rmSync(stage, { recursive: true, force: true });
  }
}
