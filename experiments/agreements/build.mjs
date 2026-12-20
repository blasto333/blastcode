// Build the standard site first. Keep the local experiment out of its public assets.
import { execFileSync } from "node:child_process";
import {
  copyFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const lab = join(root, "experiments/agreements");
const cli = join(root, "target/release/blasto");
const importer = join(lab, "target/release/blasto-agreement");
const run = (program, ...args) => execFileSync(program, args, {
  cwd: root, timeout: 240_000, maxBuffer: 1024 * 1024, encoding: "utf8",
});

for (const part of ["edge", "demos", "docs"]) {
  process.stdout.write(run(process.execPath, "website/build-" + part + ".mjs"));
}

const stage = mkdtempSync(join(lab, "build-"));
try {
  const source = join(stage, "shipping.blasto");
  const sample = join(lab, "examples/shipping");
  writeFileSync(source, run(importer, join(sample, "policy.agreement"), join(sample, "case.json")));
  const build = (file, dest, ...args) => run(cli, "build", file, "--release", ...args, "-o", join(stage, dest));
  build(source, "decision");
  build(source, "decision.wasm", "--target", "wasm32-wasip1");
  build(source, "shipping", "--emit=worker");

  const assets = join(stage, "public");
  cpSync(join(root, "website/public"), assets, { recursive: true });
  const demo = join(assets, "delivery");
  mkdirSync(demo);
  for (const file of ["delivery.css", "delivery.js"]) {
    copyFileSync(join(lab, "site", file), join(demo, file));
  }
  const delivery = join(lab, "site/delivery.blasto");
  writeFileSync(join(demo, "index.html"), run(cli, "run", delivery));

  for (const page of ["home", "cloudflare", "docs", "contact", "missing", "delivery"]) {
    build(page === "delivery" ? delivery : "website/" + page + ".blasto",
      page + ".wasm", "--target", "wasm32-wasip1");
  }
  const wasi = readFileSync(join(root, "src/wasi.mjs.template"), "utf8");
  writeFileSync(join(stage, "invoke.mjs"), wasi + "\nexport { invoke };\n");
  // The static and request-rendered HTML use the same global security policy.
  const [global] = readFileSync(join(assets, "_headers"), "utf8").split(/\r?\n\r?\n/);
  const [scope, ...rules] = global.split(/\r?\n/);
  if (scope !== "/*") throw Error("Expected global page headers");
  const headers = Object.fromEntries(rules.map(line => {
    const match = line.match(/^\s+([\w-]+): (.+)$/);
    if (!match) throw Error("Unexpected global header");
    return match.slice(1);
  }));
  if (!headers["Content-Security-Policy"]) throw Error("Missing page security policy");
  writeFileSync(join(stage, "headers.json"), JSON.stringify(headers));
  const generated = join(lab, "generated");
  rmSync(generated, { recursive: true, force: true });
  renameSync(stage, generated);
  console.log("Built native, WASI and Worker decisions and six pages in " + generated);
} finally {
  rmSync(stage, { recursive: true, force: true });
}
