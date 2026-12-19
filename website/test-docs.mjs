// Check the exact published Markdown. Never execute command snippets from the guide.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const compiler = join(root, "target/release", process.platform === "win32" ? "blasto.exe" : "blasto");
const read = file => readFileSync(join(root, file), "utf8").replaceAll("\r\n", "\n");
const asset = name => read("website/public/" + name);
const full = asset("llms-full.txt");
assert.equal(asset("docs/language.md"), full);
for (const [, file] of (asset("llms.txt") + full).matchAll(/\]\(https:\/\/blasto\.dev\/([^)]+)\)/g)) {
  assert.ok(asset(file).length > 0, file);
}

const cwd = mkdtempSync(join(tmpdir(), "blasto-docs-"));
const options = { cwd, encoding: "utf8", timeout: 60000 };
const blasto = (...args) => execFileSync(compiler, args, options).replaceAll("\r\n", "\n");
try {
  const programs = [...full.matchAll(/^```blasto\n([\s\S]*?\n)```\n\n```output\n([\s\S]*?\n)```$/gm)];
  assert.ok(programs.length > 0);
  assert.equal(programs.length, full.match(/^```blasto$/gm).length, "Every example needs an output block");
  assert.ok(programs.some(([, code]) => code === read("examples/tickets.blasto")), "Keep the doc example in sync");
  assert.ok(programs.some(([, code]) => code === read("examples/web.blasto")), "Keep the web example in sync");
  for (const [i, [, code, expected]] of programs.entries()) {
    const file = "example-" + (i + 1) + ".blasto";
    writeFileSync(join(cwd, file), code);
    assert.deepEqual(JSON.parse(blasto("check", file, "--json")), { ok: true }, file);
    assert.equal(blasto("run", file), expected, file);
    blasto("build", file, "--release", "--target", "wasm32-wasip1", "-o", "example.wasm");
    const stdout = execFileSync(process.execPath, ["--no-warnings", join(root, "tests/wasi.mjs"), "example.wasm"], options);
    assert.equal(stdout, expected, file + " (WASI)");
    if (/^test /m.test(code)) assert.equal(JSON.parse(blasto("test", file, "--json")).ok, true);
  }

  const api = JSON.parse(asset("docs/tickets.json"));
  assert.equal(api.ok, true);
  assert.equal(api.schema, "blasto.doc.v1");
  assert.deepEqual(api.functions.map(f => f.name), ["seats", "main"]);
  for (const fn of api.functions) {
    assert.ok(fn.description && asset("docs/tickets.md").includes(fn.signature));
  }
  const snippets = [...full.matchAll(/^```json\n([\s\S]*?\n)```$/gm)].map(([, text]) => JSON.parse(text));
  const routes = JSON.parse(asset("docs/routes.json")).functions;
  assert.deepEqual(snippets.find(obj => obj.path === "/price"), routes.find(f => f.name === "price").route);
  assert.deepEqual(snippets.find(obj => obj.cents), { cents: 50 });
  assert.deepEqual(snippets.find(obj => obj.message && !obj.code), { message: "Hello, Blasto!" });
  writeFileSync(join(cwd, "bad.blasto"), "fn main() { print(?) }\n");
  const bad = spawnSync(compiler, ["check", "bad.blasto", "--json"], options);
  assert.equal(bad.status, 1);
  assert.deepEqual(snippets.find(obj => obj.code === "parse"), JSON.parse(bad.stdout));
  const replay = ["replay", join(root, "examples/repair/price.blasto"), "--function", "due", "--json"];
  assert.deepEqual(snippets.find(obj => obj.failure), JSON.parse(blasto(...replay)));
  assert.deepEqual(snippets.find(obj => obj.replace), JSON.parse(read("examples/repair/reply.json")));
  console.log(programs.length + " documented programs match native and WASI output. JSON examples match the CLI.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
