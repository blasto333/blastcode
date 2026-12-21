// Publish each chapter once for selective retrieval and combine them for the reader.
import { checkBlogOutput, readPosts, summaries } from "./posts.mjs";
import { prepareUpdates } from "./updates.mjs";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const compiler = join(root, "target/release", process.platform === "win32" ? "blasto.exe" : "blasto");
const publish = (file, text) => writeFileSync(join(root, "website/public", file), text);
// Build trusted pages ahead of time. Only the separate greeting runs on request.
for (const [file, destination] of [
  ["website/home.blasto", "index.html"],
  ["website/contact.blasto", "contact/index.html"],
  ["website/missing.blasto", "404.html"],
  ["website/cloudflare.blasto", "cloudflare/index.html"],
]) {
  const html = execFileSync(compiler, ["run", file], {
    cwd: root, encoding: "utf8", timeout: 60000, maxBuffer: 256 * 1024,
  });
  if (!html.startsWith("<!doctype html>\n") || !html.endsWith("</html>\n")) {
    throw new Error("Incomplete page output from " + file);
  }
  publish(destination, html);
}

// Build the daily page and subscription feed from the same reviewed text.
const updates = prepareUpdates(readFileSync(join(root, "website/updates.json"), "utf8"));
const scratch = mkdtempSync(join(tmpdir(), "blasto-updates-"));
try {
  // Serve a static copy of the reviewed D1 export. The Blasto program owns
  // validation, escaping, layout and both interactive examples.
  const blog = join(scratch, process.platform === "win32" ? "blog.exe" : "blog");
  execFileSync(compiler, ["build", "website/blog.blasto", "-o", blog], { cwd: root, timeout: 60000 });
  const snapshot = readFileSync(join(root, "website/blog/the-last-table.json"), "utf8").replaceAll("\r\n", "\n");
  // Local authors can pipe a D1 pull directly into the renderer. Never
  // publish a different document under the reviewed revision by accident.
  const story = process.argv.includes("--blog-stdin") ? readFileSync(0, "utf8") : snapshot;
  if (story !== snapshot) throw new Error("Review the D1 export before building this revision");
  function renderStory(program, args, input, folder) {
    const html = execFileSync(program, args, { cwd: root, encoding: "utf8", timeout: 60000, input, maxBuffer: 4 * 1024 * 1024 });
    if (!html.startsWith("<!doctype html>\n") || !html.endsWith("</html>\n")) throw new Error("Incomplete blog page");
    mkdirSync(join(root, "website/public", folder), { recursive: true });
    publish(folder + "/index.html", html);
  }
  const posts = readPosts(join(root, "website/blog/posts"));
  checkBlogOutput(join(root, "website/public/blog"), posts);
  const post = join(scratch, process.platform === "win32" ? "post.exe" : "post");
  if (posts.length) execFileSync(compiler, ["build", "website/post.blasto", "-o", post], { cwd: root, timeout: 60000 });
  renderStory(blog, ["article"], story, "blog/the-last-table");
  for (const { day, slug, source } of posts) {
    renderStory(post, [slug, day], source, "blog/" + slug);
  }
  // Extract titles only once Blasto has accepted the original bytes of every article.
  renderStory(blog, ["index"], JSON.stringify(summaries(story, posts)), "blog");
  const binary = join(scratch, process.platform === "win32" ? "updates.exe" : "updates");
  execFileSync(compiler, ["build", "website/updates.blasto", "-o", binary], { cwd: root, timeout: 60000 });
  function render(format, file, rows) {
    const output = execFileSync(binary, [format], {
      cwd: root, encoding: "utf8", timeout: 60000, maxBuffer: 4 * 1024 * 1024,
      input: JSON.stringify(rows),
    });
    const end = format === "rss" ? "</rss>" : "</html>";
    if (!output.trimEnd().endsWith(end)) throw new Error("Incomplete " + file);
    publish("updates/" + file, output);
  }
  render("html", "index.html", updates);
  render("rss", "feed.xml", updates);
  for (const item of updates) {
    // Only the date derived by prepareUpdates can select the output folder.
    mkdirSync(join(root, "website/public/updates", item.day), { recursive: true });
    render("note", item.day + "/index.html", [item]);
  }
} finally {
  rmSync(scratch, { recursive: true, force: true });
}

const chapters = [
  ["quickstart", "Write, check and run one file. Choose a compiler version.", "README"],
  ["syntax", "Functions, arrays, interfaces, loops, JSON, HTML templates, grammar and limits."],
  ["cli", "Helper coverage, diagnostics, release builds, assembly and WebAssembly. Source preview after 0.5.0 includes blasto spec check FILE for offline validation. Use --results REPORT --target ID to check measured behavior. Use tests/assembly.py to check reassembled x86-64 programs on Linux. Call a Blasto function from JavaScript with --emit=browser --function name."],
  ["error-help", "Read optional hint and docs fields for common errors. Try check --json --suggest for edits checked on a copy.", "../ERROR_HELP"],
  ["documentation", "Generate docs from /// comments. Use blasto map --find NAME --json across files or read blasto-map.json from blasto map --save. Find callers, routes and tests with doc --affected or export an API with doc --openapi."],
  ["example-tests", "Run literal examples from comments with test --doc.", "../EXAMPLE_TESTS"],
  ["explore", "Compare two solutions with explore --against. Ask for the right answer before using --expect and --save-as. Run the saved case with test --extra-tests.", "../EXPLORE"],
  ["change-review", "Compare two files with diff --only-body.", "../CHANGE_REVIEW"],
  ["sdk", "Build offline on Linux x64. Use replay --isolate before and after an optional local model call with propose. Source preview only."],
  ["web", "Build a native HTTP server with typed GET routes and try --live-hotfix on Linux. Use --emit=cgi for compatible shared hosts."],
  ["worker", "Try the live Blasto greeting on Cloudflare. Build a Worker with --emit=worker and run it locally. Check routes with doctor --target=cloudflare-workers."],
  ["fix", "Use OpenAI, Anthropic, Gemini, a local model or a saved reply. Keep extra tests out of the request. Run examples on GitHub."],
  ["connect", "Save a model choice and open a verified draft PR."],
  ["repair", "Write tests and check a saved suggestion offline. Run python3 benchmarks/repairs.py --quick in the latest checkout to catch five shortcuts without a model."],
  ["generation", "Fill a missing expression with a saved reply or a model."],
  ["migration", "Translate one PHP calculation. In Blasto 0.5.0, select functions with their helpers, compare a repair in Chromium and keep a working cart open while you edit."],
];

const description = "Write TypeScript-style Blasto in .blasto files. Blasto checks your code and produces safe Rust for native apps and WebAssembly. It never runs your program as JavaScript.";
const reference = ["# Blasto language reference", description];
const index = [
  "# Blasto", "", "> " + description, "",
  readFileSync(join(root, "docs/language/agent-card.md"), "utf8").replaceAll("\r\n", "\n").trim(), "",
  "Use Blasto 0.5.0. Check `blasto --version` first. Version 0.4.0 uses incompatible syntax. To build from source, run `cargo build --release --locked` and use `target/release/blasto`.",
  "", "Look up code with `blasto map --find NAME --json`. Without the CLI, open blasto-map.json and verify the source. For a rule across inputs, see examples/empty-cart.blasto and test.each. Choose expected answers yourself. Keep --hidden-tests private.",
  "", "Use html.template for dynamic HTML, as in examples/shops.blasto. Use `JSON.parse(saved)` for typed lists. JSON list errors count items from 1. See examples/first-item.blasto for a guarded read and examples/pantry.blasto for @stdin. After a guarded JSON.parse, `else (const tooBig)` gives true for a size limit and false for bad data. See examples/check-list.blasto.",
  "", "Use suggest-tests to ask for inputs. Keep AI repairs to one calculation. Check code and tests before accepting changes. Use saved replies offline. Only use --configured or --remote with permission to share selected code and incur charges.", "", "## Language reference", ""
];
for (const [slug, description, file = slug] of chapters) {
  // The web reader accepts absolute HTTPS links. Preserve GitHub section anchors
  // when publishing the standalone guides alongside the language chapters.
  const chapter = readFileSync(join(root, "docs/language", file + ".md"), "utf8")
    .replaceAll("\r\n", "\n").trim()
    .replaceAll("](language/", "](https://github.com/blasto333/blasto/blob/main/docs/language/");
  const title = chapter.match(/^# (.+)$/m)[1];
  publish("docs/" + slug + ".md", chapter + "\n");
  index.push("- [" + title + "](https://blasto.dev/docs/" + slug + ".md): " + description);
  reference.push(chapter.replace(/^(#+) /gm, "#$1 "));
}
index.push("", "## Optional", "",
  "- [Writing guide](https://blasto.dev/llms-short.txt) for short programs. Use `blasto doc --agent` offline in the latest source.",
  "- [Four examples](https://blasto.dev/llms-examples.txt) for a label, two lines, a decision or a helper. Use `blasto doc --agent=examples` offline in the latest source.",
  "- [Text programs](https://blasto.dev/llms-text.txt) with six examples, including [a label and a number](https://blasto.dev/docs/#print-a-label-and-a-number). Use `blasto doc --agent=text` in the latest source.",
  "- [Reading guide](https://blasto.dev/llms-read.txt) for predicting output from a program and named inputs. Use `blasto doc --agent=read` or [prepare a local question](https://blasto.dev/docs/#ask-what-a-program-prints) with `doc --read-prompt file.blasto --json -- args`. Review the full source and inputs before sharing.",
  "- [Complete reference](https://blasto.dev/llms-full.txt): All chapters in one request.",
  "- [Core syntax v2](https://blasto.dev/docs/syntax-v2.json) lists checked examples. The [EBNF grammar](https://blasto.dev/docs/blasto.ebnf) includes source previews.",
  "- [Built-in functions](https://blasto.dev/docs/builtins.json) from `blasto doc --builtins --json` in the latest source. Check signatures before calling Rust-backed functions.",
  "- [Example function index](https://blasto.dev/docs/tickets.json): Compiler-generated signatures and descriptions.",
  "- [Example routes](https://blasto.dev/docs/routes.json): Paths, input bounds and JSON response fields.",
  "- [Repository](https://github.com/blasto333/blasto): Source, examples and installation instructions."
);
publish("llms.txt", index.join("\n") + "\n");
for (const [name, flag] of [["short", "--agent"], ["text", "--agent=text"], ["read", "--agent=read"], ["examples", "--agent=examples"]]) {
  publish("llms-" + name + ".txt", execFileSync(compiler, ["doc", flag],
    { cwd: root, encoding: "utf8" }).replaceAll("\r\n", "\n"));
}
const markdown = reference.join("\n\n") + "\n";
publish("llms-full.txt", markdown);
publish("docs/language.md", markdown);
// Blasto builds the reference and its table of contents before it ships.
const referenceHTML = execFileSync(compiler, ["run", "website/docs.blasto"], {
  cwd: root, encoding: "utf8", input: markdown, timeout: 60000, maxBuffer: 4 * 1024 * 1024,
});
if (!referenceHTML.endsWith("</html>\n")) throw new Error("Incomplete reference");
publish("docs/index.html", referenceHTML);

for (const format of ["md", "json"]) {
  const args = ["doc", "examples/tickets.blasto"];
  if (format === "json") args.push("--json");
  const output = execFileSync(compiler, args, { cwd: root, encoding: "utf8" });
  publish("docs/tickets." + format, output.replaceAll("\r\n", "\n"));
}
const grammar = markdown.match(/^### Compact grammar\n[\s\S]*?^```text\n([\s\S]*?)^```$/m);
if (!grammar || !grammar[1].startsWith("file ")) throw new Error("Missing Blasto grammar");
publish("docs/blasto.ebnf", grammar[1]);
publish("docs/syntax-v2.json", readFileSync(join(root, "verification/syntax/v2.json"), "utf8").replaceAll("\r\n", "\n"));
publish("docs/builtins.json", execFileSync(compiler, ["doc", "--builtins", "--json"],
  { cwd: root, encoding: "utf8" }).replaceAll("\r\n", "\n"));
publish("docs/routes.json", execFileSync(compiler, ["doc", "examples/web.blasto", "--json"],
  { cwd: root, encoding: "utf8" }).replaceAll("\r\n", "\n"));
console.log("Built " + chapters.length + " chapters, agent guides and generated API examples.");
