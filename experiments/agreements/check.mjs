// Use a checkout with both release binaries built. No secrets or remote models.
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";

const root = fileURLToPath(new URL("../../", import.meta.url));
const lab = "experiments/agreements";
const cli = "target/release/blasto";
const importer = lab + "/target/release/blasto-agreement";
const [, , wrangler, ...extra] = process.argv;
if (!wrangler || extra.some(x => !["--cedar", "--media"].includes(x))) {
  throw new Error("Usage: node experiments/agreements/check.mjs PATH_TO_WRANGLER [--cedar] [--media]");
}
function run(program, ...args) {
  execFileSync(program, args, { cwd: root, stdio: "inherit" });
}
const node = (file, ...args) => run(process.execPath, lab + "/" + file + ".mjs", ...args);

run("cargo", "test", "--manifest-path", lab + "/Cargo.toml", "--locked");
node("tests/policies", cli, importer);
node("tests/authority", cli, importer);
node("studio/test", cli);
if (extra.includes("--cedar")) node("cedar/replay");
for (const name of ["infer", "observe", "read-frame"]) node("migrate/tests/" + name);
for (const name of ["source", "inventory", "convert"]) node("migrate/tests/" + name, cli);
if (extra.includes("--media")) node("migrate/tests/capture");
for (const test of ["knowledge", "advisor", "inventory", "discover", "providers", "interview"]) {
  node("infra/tests/" + test);
}
node("infra/tests/setup", cli, resolve(wrangler));
for (const flags of [[], ["--target", "wasm32-wasip1"]]) {
  run(cli, "test", lab + "/site/delivery.blasto", ...flags);
}
node("build");
for (const part of ["edge", "demos", "docs"]) run(process.execPath, "website/test-" + part + ".mjs");
node("tests/workers", resolve(wrangler));
