import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const compiler = join(root, "target/release", process.platform === "win32" ? "blasto.exe" : "blasto");
const blasto = (...args) => execFileSync(compiler, args, { cwd: root, encoding: "utf8" });
const demos = join(root, "website/public/demos");
const index = {};
mkdirSync(demos, { recursive: true });

for (const [input, args] of [
  ["examples/hello.blasto", []],
  ["examples/gate.blasto", ["Alex", "4", "3"]],
  ["examples/migration/cart.blasto", ["5", "3"]],
]) {
  const file = input.split("/").pop();
  const slug = file.slice(0, -".blasto".length);
  const wasm = join(demos, slug + ".wasm");
  const rust = join(root, "target", slug + ".rs");
  blasto("build", input, "--release", "--target", "wasm32-wasip1", "-o", wasm);
  blasto("build", input, "--emit=rust", "-o", rust);
  index[slug] = {
    file,
    args,
    source: readFileSync(join(root, input), "utf8"),
    rust: readFileSync(rust, "utf8"),
    output: blasto("run", input, "--release", "--", ...args),
  };
}
writeFileSync(join(demos, "index.json"), JSON.stringify(index, null, 2) + "\n");
