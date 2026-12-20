// Publish each chapter once for selective retrieval and combine them for the reader.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const compiler = join(root, "target/release", process.platform === "win32" ? "blasto.exe" : "blasto");
const publish = (file, text) => writeFileSync(join(root, "website/public", file), text);
// Build trusted pages ahead of time. Only the separate greeting runs on request.
for (const [file, destination] of [
  ["website/home.blasto", "index.html"],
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

const chapters = [
  ["quickstart", "Write, check and run one file. Choose a compiler version.", "README"],
  ["syntax", "Types, grammar and limits. After 0.4.0, try if blocks, for and while loops, growable lists, JSON and html.template for web pages."],
  ["cli", "Helper coverage, diagnostics, release builds, assembly and WebAssembly. Use tests/assembly.py to check reassembled x86-64 programs on Linux. After 0.4.0, call a Blasto function from JavaScript with --emit=browser --function name."],
  ["error-help", "Read optional hint and docs fields for common errors after 0.4.0. Try check --json --suggest for edits checked on a copy.", "../ERROR_HELP"],
  ["documentation", "Generate docs from /// comments. After 0.4.0, use blasto map --find NAME --json across files or read blasto-map.json from blasto map --save. Find callers, routes and tests with doc --affected or export an API with doc --openapi."],
  ["example-tests", "Run literal examples from comments with test --doc after 0.4.0.", "../EXAMPLE_TESTS"],
  ["explore", "After 0.4.0, compare two solutions with explore --against. Ask for the right answer before using --expect and --save-as. Run the saved case with test --extra-tests.", "../EXPLORE"],
  ["change-review", "Compare two files with diff --only-body after 0.4.0.", "../CHANGE_REVIEW"],
  ["sdk", "Build offline on Linux x64. Use replay --isolate before and after an optional local model call with propose. Source preview only."],
  ["web", "Build a native HTTP server with typed GET routes and try --live-hotfix on Linux in 0.4.0. After 0.4.0, use --emit=cgi for compatible shared hosts."],
  ["worker", "Try the live Blasto greeting on Cloudflare. Build a Worker with --emit=worker and run it locally. After 0.4.0, check routes with doctor --target=cloudflare-workers."],
  ["fix", "Use OpenAI, Anthropic, Gemini, a local model or a saved reply. Keep extra tests out of the request. Run examples on GitHub."],
  ["connect", "Save a model choice and open a verified draft PR in 0.4.0."],
  ["repair", "Write tests and check a saved suggestion offline. Run python3 benchmarks/repairs.py --quick in the latest checkout to catch five shortcuts without a model."],
  ["generation", "Fill a missing expression with a saved reply or a model."],
  ["migration", "Translate one PHP calculation in 0.4.0. In the development checkout, select functions with their helpers, compare a repair in Chromium and keep a working cart open while you edit."],
];

const description = "Blasto compiles typed .blasto files to native programs and WASI WebAssembly through Rust.";
const reference = ["# Blasto language reference", description];
const index = [
  "# Blasto", "", "> " + description, "",
  readFileSync(join(root, "docs/language/agent-card.md"), "utf8").replaceAll("\r\n", "\n").trim(), "",
  "Check `blasto --version` first. Use `blasto run main.blasto` on 0.2.0 or later. " +
  "Version 0.2.1 adds `blasto main.blasto`. Use 0.3.0 or later for typed inputs, bool, if/else, test, replay, fix, generate, doc, import php, @GET and serve.",
  "", "Blasto 0.4.0 adds `test --coverage`, `suggest-tests`, `connect`, `fix --pr`, `fix --auto-pr`, `serve --watch-ms` and `alerts`. Check `blasto --help`. Only the signature goes to a test suggestion model. Choose expected answers from requirements.",
  "", "Source experiments after 0.4.0 require a fresh checkout. Build with `cargo build --release --locked`. The first build fetches pinned dependencies and needs C build tools. Look for `--affected` in `target/release/blasto --help`. Look for `test for` to check a rule across several values, as in examples/empty-cart.blasto. Each case counts as a test. Keep private rules in --hidden-tests. Look for `--list` for the Tree-sitter PHP importer and the Blasto homepage example. Run `target/release/blasto check examples/shops.blasto` to check template support. Use html.template for variable HTML text in any .blasto file. Pass plain values to {{ name }} between fixed tags. See examples/browser/page.blasto for a conditional template. Only `test --doc` runs examples in comments. Run ordinary tests separately. For records, check examples/products.blasto and use doc --json for field types. Only !pure helpers can take or return records, as in examples/tea.blasto. Keep records out of main, web and browser signatures and suggest-tests. For growable lists, see examples/groceries.blasto. Use push, set and remove on the original list. Use an if try statement with a final else to handle a failed update, as in examples/remove-item.blasto. To read a saved list, use json.decode(saved) in a typed list declaration as in examples/reload.blasto. Strict native and WASI JSON list errors count items from 1. List indexes start at 0. Read redirected text with @stdin on a single str parameter of main. See examples/pantry.blasto. Use run --save-as with a new path to keep a successful result. Use if let for a damaged list, missing item or integer outside its range. See examples/menu.blasto for a web route. After if let with json.decode, else (too_big) gives true for a size limit and false for bad data. Use fail in main to cancel a save. See examples/first-item.blasto and examples/check-list.blasto. For read-only list inputs use examples/prices.blasto. Keep list parameters, standard input, loops, mutable locals, guarded reads and record declarations out of files for AI repairs.",
  "", "Start with one `fn main()`. Use `blasto check main.blasto --json` before running trusted code. " +
  "For the offline Linux x64 SDK, use `./bin/blasto`. " +
  "For single-file namespaces after 0.4.0, check examples/totals.blasto and use the full name, such as cart.total. Keep repair targets and web entry points unqualified. Module imports, outbound HTTP and async syntax are still planned. Use saved replies for offline checks. --model defaults to local Ollama. Use --remote or a saved hosted model with --configured only with permission to share code and incur API charges.", "", "## Language reference", ""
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
  "- [Core syntax v1](https://blasto.dev/docs/syntax-v1.json) lists checked examples. The [EBNF grammar](https://blasto.dev/docs/blasto.ebnf) includes source previews.",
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

for (const format of ["md", "json"]) {
  const args = ["doc", "examples/tickets.blasto"];
  if (format === "json") args.push("--json");
  const output = execFileSync(compiler, args, { cwd: root, encoding: "utf8" });
  publish("docs/tickets." + format, output.replaceAll("\r\n", "\n"));
}
const grammar = markdown.match(/^### Compact grammar\n[\s\S]*?^```text\n([\s\S]*?)^```$/m);
if (!grammar || !grammar[1].startsWith("file ")) throw new Error("Missing Blasto grammar");
publish("docs/blasto.ebnf", grammar[1]);
publish("docs/syntax-v1.json", readFileSync(join(root, "verification/syntax/v1.json"), "utf8").replaceAll("\r\n", "\n"));
publish("docs/builtins.json", execFileSync(compiler, ["doc", "--builtins", "--json"],
  { cwd: root, encoding: "utf8" }).replaceAll("\r\n", "\n"));
publish("docs/routes.json", execFileSync(compiler, ["doc", "examples/web.blasto", "--json"],
  { cwd: root, encoding: "utf8" }).replaceAll("\r\n", "\n"));
console.log("Built " + chapters.length + " chapters, agent guides and generated API examples.");
