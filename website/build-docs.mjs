// Publish each chapter once for selective retrieval and combine them for the reader.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const compiler = join(root, "target/release", process.platform === "win32" ? "blasto.exe" : "blasto");
const publish = (file, text) => writeFileSync(join(root, "website/public", file), text);
const chapters = [
  ["quickstart", "Write, check and run one file. Choose a compiler version."],
  ["syntax", "Types, operators, limits and compact grammar."],
  ["cli", "Diagnostics, release builds, assembly and WebAssembly."],
  ["documentation", "Generate Markdown and JSON from /// comments. Source preview only."],
  ["sdk", "Use the self-contained Linux x64 development kit offline. Source preview only."],
  ["web", "Build a native HTTP server with typed GET routes. Source preview only."],
  ["repair", "Declare tests and verify saved edits offline. Source preview only."],
];

const description = "Blasto compiles typed .blasto files to native programs and WASI WebAssembly through Rust.";
const reference = ["# Blasto language reference", description];
const index = [
  "# Blasto", "", "> " + description, "",
  "Check `blasto --version` first. Use `blasto run main.blasto` on 0.2.0 or later. " +
  "npm 0.2.1 adds `blasto main.blasto`. Only the 0.3.0 source preview supports test, replay, doc, @GET and serve.",
  "", "Start with one `fn main()`. Use `blasto check main.blasto --json` before running trusted code. " +
  "For the offline Linux x64 SDK, use `./bin/blasto`. " +
  "The current subset has no branches, loops, imports, outbound HTTP or async syntax.", "", "## Language reference", ""
];
for (const [slug, description] of chapters) {
  const file = slug === "quickstart" ? "README" : slug;
  const chapter = readFileSync(join(root, "docs/language", file + ".md"), "utf8").replaceAll("\r\n", "\n").trim();
  const title = chapter.match(/^# (.+)$/m)[1];
  publish("docs/" + slug + ".md", chapter + "\n");
  index.push("- [" + title + "](https://blasto.dev/docs/" + slug + ".md): " + description);
  reference.push(chapter.replace(/^(#+) /gm, "#$1 "));
}
index.push("", "## Optional", "",
  "- [Complete reference](https://blasto.dev/llms-full.txt): All chapters in one request.",
  "- [Example function index](https://blasto.dev/docs/tickets.json): Compiler-generated signatures and descriptions.",
  "- [Example routes](https://blasto.dev/docs/routes.json): Paths, input bounds and JSON response fields.",
  "- [Repository](https://github.com/blasto333/blasto): Source, examples and installation instructions."
);
publish("llms.txt", index.join("\n") + "\n");
const markdown = reference.join("\n\n") + "\n";
publish("llms-full.txt", markdown);
publish("docs/language.md", markdown);

for (const format of ["md", "json"]) {
  const args = ["doc", "examples/tickets.blasto"];
  if (format === "json") args.push("--json");
  const output = execFileSync(compiler, args, { cwd: root, encoding: "utf8" });
  publish("docs/tickets." + format, output.replaceAll("\r\n", "\n"));
}
publish("docs/routes.json", execFileSync(compiler, ["doc", "examples/web.blasto", "--json"],
  { cwd: root, encoding: "utf8" }).replaceAll("\r\n", "\n"));
console.log("Built " + chapters.length + " chapters, agent guides and generated API examples.");
