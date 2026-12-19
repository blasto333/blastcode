import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const compiler = join(root, "target/release", process.platform === "win32" ? "blasto.exe" : "blasto");
const blasto = (...args) => execFileSync(compiler, args, { cwd: root, encoding: "utf8" });
const demos = join(root, "website/public/demos");
const index = {};
const hashes = {};
const worker = readFileSync(join(root, "website/demo-worker.js"), "utf8");
mkdirSync(join(demos, "workers"), { recursive: true });

for (const [input, args] of [
  ["examples/hello.blasto", []],
  ["examples/gate.blasto", ["Alex", "4", "3"]],
  ["examples/migration/cart.blasto", ["5", "3"]],
]) {
  const file = input.split("/").pop();
  const slug = file.slice(0, -".blasto".length);
  const wasm = join(demos, slug + ".wasm");
  const rust = join(root, "target", slug + ".rs");
  blasto("build", input, "--emit=rust", "-o", rust);
  // Same checks and optimization as the CLI. Only the browser demos import a
  // fixed-size memory from their host. This does not change ordinary WASI builds.
  execFileSync("rustc", [rust, "--crate-name", "blasto_main", "--edition=2021",
    "--target", "wasm32-wasip1", "-O", "-C", "overflow-checks=yes", "-C", "strip=debuginfo",
    "-C", "link-arg=--import-memory", "-C", "link-arg=--max-memory=4194304", "-o", wasm]);
  const bytes = readFileSync(wasm);
  if (bytes.length > 256 * 1024) throw new Error("Demo exceeds 256 KiB");
  hashes[slug] = createHash("sha256").update(bytes).digest("base64");
  writeFileSync(join(demos, "workers", slug + ".js"),
    'const programBase64 = "' + bytes.toString("base64") + '";\n' + worker);
  index[slug] = {
    file,
    args,
    source: readFileSync(join(root, input), "utf8"),
    rust: readFileSync(rust, "utf8"),
    output: blasto("run", input, "--release", "--", ...args),
  };
}
writeFileSync(join(demos, "index.json"), JSON.stringify(index, null, 2) + "\n");
writeFileSync(join(demos, "hashes.js"), "export default Object.freeze(" + JSON.stringify(hashes) + ");\n");
