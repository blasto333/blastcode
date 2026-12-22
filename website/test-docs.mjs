// Check the exact published Markdown. Never execute command snippets from the guide.
import assert from "node:assert/strict";
import { prepareUpdates } from "./updates.mjs";
import "./test-updates.mjs";
import "./test-steakhouse.mjs";
import "./test-growth.mjs";
import "./test-tour.mjs";
import "./test-reports.mjs";
import "./test-posts.mjs";
import { readPosts, summaries } from "./posts.mjs";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const compiler = join(root, "target/release", process.platform === "win32" ? "blasto.exe" : "blasto");
const read = file => readFileSync(join(root, file), "utf8").replaceAll("\r\n", "\n");
const asset = name => read("website/public/" + name);
const full = asset("llms-full.txt");
for (const page of ["index.html", "docs/index.html", "updates/index.html"]) {
  assert.ok(asset(page).includes('property="og:image" content="https://blasto.dev/blasto-social.png"'));
}
for (const [file, width, height] of [["blasto-social.png", 1200, 630], ["blasto-banner.png", 1280, 464], ["blasto-repair.png", 1440, 728]]) {
  const png = readFileSync(join(root, "website/public", file));
  assert.equal(png.toString("ascii", 1, 4), "PNG");
  assert.equal(png.readUInt32BE(16), width);
  assert.equal(png.readUInt32BE(20), height);
}
const handout = "blasto-vision.pdf";
assert.ok(asset("index.html").includes('href="/' + handout + '"'));
for (const page of ["README.md", "GOALS.md"]) assert.ok(read(page).includes("website/public/" + handout));
const pdf = readFileSync(join(root, "website/public", handout));
assert.equal(pdf.subarray(0, 5).toString(), "%PDF-");
assert.ok(pdf.subarray(-32).toString().trimEnd().endsWith("%%EOF"));
assert.equal(asset("docs/language.md"), full);
assert.equal(asset("index.html").match(/<video\b/g)?.length, 1);
assert.ok(asset("index.html").includes('preload="none" controls playsinline'));
assert.ok(asset("index.html").includes('data-copy="winget"'));
assert.ok(asset("index.html").includes('winget install --id BlastoInc.Blasto --exact --source winget'));
for (const id of ["seat-count", "seat-request", "seat-check", "seat-pr", "seat-review"]) {
  assert.ok(asset("index.html").includes('aria-controls="' + id + '"'));
  assert.ok(asset("index.html").includes('<article id="' + id + '"'));
}
assert.ok(asset("index.html").includes('href="/docs/#use-a-hosted-model"'));
assert.ok(asset("docs/fix.md").includes("## Use a hosted model\n"));
assert.ok(asset("index.html").includes('href="/docs/#find-a-missing-test"'));
assert.ok(asset("docs/fix.md").includes("## Find a missing test\n"));
assert.ok(asset("llms.txt").includes("suggest-tests"));
assert.ok(asset("llms.txt").includes("blasto map --find NAME --json"));
assert.ok(full.includes("## Find a function in a project"));
assert.ok(asset("llms.txt").includes("blasto-map.json"));
assert.ok(full.includes("## Share a map with a file-only agent"));
execFileSync(compiler, ["map", "examples/shopping", "--check"], { cwd: root });
assert.ok(full.includes("blasto map examples/shopping --find grocery --json"));
assert.equal(asset("llms-short.txt"), read("src/agent/short.txt"));
assert.equal(asset("llms-short.txt"), JSON.parse(execFileSync(compiler, ["doc", "--agent", "--json"],
  { cwd: root, encoding: "utf8" })).guide);
const reading = JSON.parse(execFileSync(compiler,
  ["doc", "--read-prompt", "examples/gate.blasto", "--json", "--", "Jo", "3", "4"],
  { cwd: root, encoding: "utf8" }));
assert.equal(reading.schema, "blasto.read-prompt.v1");
assert.equal(reading.messages[0].content, asset("llms-read.txt"));
assert.equal(reading.messages[1].content.replaceAll("\r\n", "\n"),
  read("examples/gate.blasto").trimEnd() + '\nname = "Jo"\nseats = 3\ngroup = 4\nOutput:');
assert.equal(execFileSync(compiler, ["run", "examples/gate.blasto", "--", "Jo", "3", "4"],
  { cwd: root, encoding: "utf8" }).trim(), "Waitlist");
for (const flag of ["--agent=examples", "--read-prompt", "--against", "--affected", "--openapi", "--only-body", "--doc", "--target=cloudflare-workers", "--emit=browser", "--emit=cgi"]) {
  assert.ok(asset("llms.txt").includes(flag), flag);
  assert.ok(asset("docs/cli.md").includes(flag), flag);
}
for (const guide of ["change-review", "error-help", "example-tests"]) {
  assert.doesNotMatch(asset("docs/" + guide + ".md"), /\]\(language\//);
}
assert.ok(asset("index.html").includes('href="/docs/#connect-ai-and-open-a-draft-pr"'));
assert.ok(asset("docs/connect.md").includes("# Connect AI and open a draft PR\n"));
assert.ok(asset("docs/connect.md").includes("--auto-pr OWNER/REPO"));
assert.ok(asset("index.html").includes('href="/docs/#find-a-small-example-to-review"'));
assert.ok(asset("docs/explore.md").startsWith("# Find a small example to review\n"));
assert.ok(asset("index.html").includes('href="/docs/#keep-the-example-as-a-test"'));
assert.ok(asset("docs/explore.md").includes("## Keep the example as a test\n"));
for (const flag of ["--expect", "--save-as", "--extra-tests"]) {
  assert.ok(asset("llms.txt").includes(flag) && asset("docs/explore.md").includes(flag));
}
assert.ok(asset("docs/syntax.md").includes("## Add up a list of prices\n"));
assert.ok(asset("llms.txt").includes("--configured"));
assert.ok(asset("index.html").includes('href="/docs/#run-example-tests-on-github"'));
assert.ok(asset("docs/fix.md").includes("## Run example tests on GitHub\n"));
for (const provider of ["openai", "anthropic", "gemini"]) {
  for (const page of ["index.html", "docs/fix.md"]) {
    assert.ok(asset(page).includes("--remote " + provider + " --model MODEL_ID"));
    assert.ok(asset(page).includes(provider.toUpperCase() + "_API_KEY"));
  }
}
assert.ok(asset("index.html").includes('href="/docs/#check-a-fix-in-docker"'));
assert.ok(asset("docs/sdk.md").includes("## Check a fix in Docker\n"));
assert.ok(asset("docs/repair.md").includes("./bin/blasto propose examples/cart.blasto --function total --request"));
assert.ok(asset("docs/repair.md").includes('--reply "$work/reply.json" --isolate --json'));
for (const reply of ["", " --reply examples/repair/cart-reply.json"]) {
  const command = "./bin/blasto replay examples/cart.blasto --function total" + reply + " --isolate --json";
  assert.ok(asset("docs/sdk.md").includes(command));
  assert.ok(read("packaging/sdk/README.md").includes(command));
}
for (const [, file] of (asset("llms.txt") + full).matchAll(/\]\(https:\/\/blasto\.dev\/([^)]+)\)/g)) {
  if (file.startsWith("#")) {
    assert.ok(asset("index.html").includes('id="' + file.slice(1) + '"'), file);
  } else if (file.startsWith("docs/#")) {
    // Section links point into the rendered guide, not to files on disk.
    const headings = full.matchAll(/^#{1,4} (.+)$/gm);
    assert.ok(Array.from(headings, ([, label]) =>
      label.toLowerCase().replace(/[^a-z0-9\s-]/g, "").trim().replace(/\s+/g, "-")
    ).includes(file.slice("docs/#".length)), file);
  } else {
    assert.ok(asset(file.endsWith("/") ? file + "index.html" : file).length > 0, file);
  }
}

const cwd = mkdtempSync(join(tmpdir(), "blasto-docs-"));
const options = { cwd, encoding: "utf8", timeout: 60000 };
const blasto = (...args) => execFileSync(compiler, args, options).replaceAll("\r\n", "\n");
try {
  const pantry = join(root, "examples/pantry.blasto");
  const pantryExe = join(cwd, process.platform === "win32" ? "pantry.exe" : "pantry");
  blasto("build", pantry, "--release", "-o", pantryExe);
  const add = (item, input) => execFileSync(pantryExe, [item], { ...options, input });
  execFileSync(compiler, ["run", pantry, "--save-as", "today.json", "--", "Bread"], {
    ...options, input: '["Milk"]\n',
  });
  const today = readFileSync(join(cwd, "today.json"), "utf8");
  assert.equal(today, '["Milk","Bread"]\n');
  const next = add("Apples", today);
  assert.equal(next, '["Milk","Bread","Apples"]\n');
  assert.ok(asset("docs/cli.md").includes(today) && asset("docs/cli.md").includes(next));
  assert.ok(asset("docs/cli.md").includes("--save-as today.json -- Bread"));
  const damaged = spawnSync(pantryExe, ["Bread"], { ...options, input: '["Milk",7]\n' });
  assert.ok(damaged.status > 0 && damaged.stdout === "");
  const diagnostic = "invalid JSON list at item 2: expected a string";
  assert.ok(damaged.stderr.includes(diagnostic) && !damaged.stderr.includes("Milk"));
  assert.ok(asset("docs/cli.md").includes(diagnostic));
  assert.ok(asset("llms.txt").includes("JSON list errors count items from 1"));
  const corrected = add("Bread", '["Milk","Tea"]\n');
  assert.equal(corrected, '["Milk","Tea","Bread"]\n');
  assert.ok(asset("docs/cli.md").includes(corrected.trim()));
  assert.ok(asset("llms.txt").includes("const book: Book = JSON.parse(text);"));
  assert.ok(asset("docs/syntax.md").includes(read("examples/read-ticket.blasto").trim()));
  assert.ok(asset("docs/syntax.md").includes("## Read one ticket from JSON\n"));
  const home = join(root, "website/home.blasto");
  assert.ok(asset("index.html").includes("TypeScript-style syntax"));
  assert.ok(asset("index.html").includes(read("examples/hello.blasto").trim()));
  const version = read("Cargo.toml").match(/^version = "([^"]+)"/m)[1];
  for (const page of ["index.html", "llms.txt"]) {
    assert.ok(asset(page).includes("Blasto " + version), page + " should identify the compiler for its examples");
  }
  assert.ok(asset("index.html").includes("0.4.0 packages use earlier syntax"));
  const release = asset("index.html").match(/Windows x64 · v(\d+\.\d+\.\d+)/)?.[1];
  assert.ok(release, "Show the Windows download version");
  for (const download of [`Blasto-${release}-x64.msi`, `blasto-${release}-win32-x64.zip`,
    `blasto-${release}-linux-x64.tar.gz`, `blasto-${release}-darwin-arm64.tar.gz`, "SHA256SUMS"]) {
    const url = `https://github.com/blastoinc/blasto/releases/download/v${release}/${download}`;
    assert.ok(asset("index.html").includes(url) && read("README.md").includes(url), url);
  }
  blasto("build", home, "--release", "--target", "wasm32-wasip1", "-o", "home.wasm");
  const rendered = execFileSync(process.execPath, ["--no-warnings", join(root, "tests/wasi.mjs"), "home.wasm"], options);
  assert.equal(rendered, asset("index.html"), "Native and WASI homepages must match");
  assert.ok(rendered.includes("github.com/blastoinc/blasto/blob/main/website/home.blasto"));
  assert.deepEqual(JSON.parse(blasto("test", home, "--json")).ok, true);
  const readme = read("README.md");
  const story = rendered.match(/<section [^>]*id="story"[\s\S]*?<\/section>/)[0];
  const profile = "https://github.com/serhii-antifieiev";
  assert.ok(story.includes('href="' + profile + '"'));
  assert.ok(rendered.indexOf('id="install"') > 0 && rendered.indexOf(story) > rendered.indexOf('id="install"'));
  assert.ok(rendered.indexOf(story) < rendered.indexOf("<footer"));
  assert.ok(story.includes("Charlie") && story.includes("GOALS.md#how-blasto-started"));
  assert.ok(readme.indexOf("## Installers and testing") > 0 && readme.indexOf("Charlie") > readme.indexOf("## Installers and testing"));
  for (const doc of [readme, read("GOALS.md"), asset("docs/quickstart.md")]) {
    assert.ok(doc.includes("[Serhii Antifieiev](" + profile + ")"));
  }
  assert.ok(readme.includes("GOALS.md#how-blasto-started") && read("GOALS.md").includes("## How Blasto started"));
  assert.ok(asset("docs/quickstart.md").includes("https://blasto.dev/#story"));
  const film = rendered.match(/<figure [^>]*id="film"[\s\S]*?<\/figure>/)[0];
  assert.ok(film.includes('src="/blasto.mp4"') && film.includes('poster="/blasto-film.jpg"'));
  assert.ok(film.includes("32 sec") && readme.includes("32 seconds"));
  assert.ok(film.includes('aria-describedby="film-description"'));
  const description = film.match(/<span id="film-description" hidden>([^<]+)<\/span>/)[1];
  assert.ok(read("GOALS.md").includes(description));
  assert.ok(readme.includes('href="website/public/blasto.mp4"'));
  assert.ok(readme.includes('src="docs/blasto-demo.webp"') && readme.includes("prefers-reduced-motion"));
  assert.ok(rendered.includes('href="#projects"'));
  const projects = rendered.match(/<section [^>]*id="projects"[\s\S]*?<\/section>/)[0];
  const names = [...projects.matchAll(/<h3>([^<]+)<\/h3>/g)].map(match => match[1]);
  assert.deepEqual(names, ["Blasto AI", "Blasto Spec", "Blasto"]);
  for (const name of names) assert.ok(readme.includes(name) && description.includes(name));
  assert.equal(projects.match(/· Prototype/g)?.length, 2);
  assert.ok(projects.includes("Start with one rule.") && projects.includes("rebuild a feature or the whole app"));
  assert.ok(projects.includes("test the result"));
  assert.ok(projects.includes('href="#walkthrough"'));
  assert.ok(projects.includes('href="#site-spec"'));
  const siteSpec = rendered.match(/<aside id="site-spec"[\s\S]*?<\/aside>/)[0];
  for (const path of ["", "/tree/main/website", "/tree/main/website/spec"]) {
    assert.ok(siteSpec.includes('href="https://github.com/blastoinc/blasto' + path + '"'));
  }
  assert.ok(asset("cloudflare/index.html").includes('href="https://github.com/blastoinc/blasto/blob/main/website/spec/greeting.json"'));
  assert.ok(readme.includes("website/spec/") && read("website/spec/README.md").includes("cart.json"));
  assert.ok(siteSpec.includes('href="/docs/#check-a-spec-offline"'));
  assert.ok(asset("docs/cli.md").includes("## Check a spec offline"));
  assert.ok(asset("llms.txt").includes("blasto spec check FILE"));
  const cartSpec = blasto("spec", "check", join(root, "website/spec/cart.json")).trim();
  assert.ok(asset("docs/cli.md").includes(cartSpec));
  assert.deepEqual(JSON.parse(cartSpec), { state: "valid", examples: 4 });
  assert.deepEqual(JSON.parse(blasto("spec", "check", join(root, "spec/room.json"),
    "--results", join(root, "spec/room-results-v2.json"), "--target", "python")),
    { state: "examples-match", target: "python", examples: 2 });
  assert.ok(read("GOALS.md").includes("After Undo there should be four seats left."));
  const trip = JSON.parse(read("website/spec/tour.json"));
  assert.ok(projects.includes("Three tickets. Four seats."));
  assert.ok(projects.includes('href="https://github.com/blastoinc/blasto/blob/main/website/spec/tour.json"'));
  assert.ok(projects.includes('href="https://github.com/blastoinc/blasto/blob/main/website/tour.blasto"'));
  assert.ok(projects.includes("<legend>How many seats should the app reserve?</legend>"));
  assert.ok(projects.includes("The app counts paid tickets. Guides ride free. Pick a group to see who gets a seat."));
  assert.deepEqual([...projects.matchAll(/name="party" id="party-([a-z]+)"( checked)?>/g)]
    .map(row => [row[1], Boolean(row[2])]), [["one", true], ["two", false], ["none", false]]);
  const bookings = [...projects.matchAll(/<div class="booking">([\s\S]*?)<\/div>/g)];
  assert.equal(bookings.length, 3);
  const parties = [
    ["one", "3 guests + 1 guide", "The guide has no seat."],
    ["two", "4 guests + 2 guides", "Neither guide has a seat."],
    ["none", "2 guests only", "Everyone has a seat."],
  ];
  for (const [index, [id, label, outcome]] of parties.entries()) {
    const { inputs, expected } = trip.examples[index];
    const row = bookings[index][1];
    assert.ok(projects.includes('<label for="party-' + id + '">' + label + '</label>'));
    assert.ok(!row.includes(label));
    assert.ok(row.includes("App reserves <strong>" + inputs.guests + " seats</strong>"));
    assert.ok(row.includes("Group needs <strong>" + expected + " seats</strong>"));
    const status = inputs.guests === expected ? "passes" : "fails";
    assert.ok(row.includes('<strong class="' + status + '">' + outcome + '</strong>'));
  }
  assert.ok(projects.includes("When everyone pays, counting tickets gives the right answer. That test alone would miss the bug."));
  assert.ok(projects.includes('href="https://github.com/blastoinc/blasto/blob/main/ai/README.md#ask-about-a-tour"'));
  assert.ok(read("ai/README.md").includes("## Ask about a tour\n"));
  for (const args of [["open"], ["pair", "yes"]]) {
    const questions = JSON.parse(execFileSync(process.execPath, ["ai/tour.mjs", ...args],
      { cwd: root, encoding: "utf8", timeout: 5000 }));
    assert.equal(questions.length, 1);
    assert.ok(projects.includes(questions[0]));
    assert.ok(read("ai/README.md").includes(questions[0]));
  }
  assert.ok(projects.includes("Book 4 seats if both guides meet them there, 5 if one rides and 6 if both ride."));
  // Check the class question and its numeric draft labels separately.
  const proposals = JSON.parse(execFileSync(process.execPath,
    ["ai/propose.mjs", "ai/room-context.json", "--review", "ai/room-review.json", "ai/room-reply.json"],
    { cwd: root, encoding: "utf8" }));
  assert.equal(proposals.length, 1);
  const [proposal] = proposals;
  assert.deepEqual(proposal.inputs, { guests: 5 });
  assert.ok(read("ai/README.md").includes(proposal.question));
  for (let seatsLeft = 0; seatsLeft <= 5; seatsLeft++) {
    const label = seatsLeft + (seatsLeft === 1 ? " seat left" : " seats left");
    const notes = join(cwd, "try-rule.json");
    writeFileSync(notes, JSON.stringify({
      version: 1, operation: "room.seats.v1", baseRevision: 0,
      decisions: [{ id: "example", guests: 5, seatsLeft }],
    }));
    const candidate = JSON.parse(execFileSync(process.execPath,
      ["ai/define.mjs", "ai/room-context.json", notes], { ...options, cwd: root }));
    assert.equal(candidate.examples[0].rule, "After 5 arrivals, show " + label + ".");
  }
  // Every local link on the homepage should still lead to an existing section.
  for (const [, anchor] of rendered.matchAll(/<a [^>]*href="#([^"]+)"/g)) {
    assert.ok(rendered.includes('id="' + anchor + '"'), "Missing homepage anchor " + anchor);
  }
  assert.ok(readme.includes('href="GOALS.md"') && readme.includes('href="#get-blasto"'));
  assert.ok(readme.includes("## Get Blasto"));
  assert.ok(rendered.includes('href="https://github.com/blastoinc/blasto/blob/main/GOALS.md"'));
  assert.ok(full.includes("GOALS.md#one-codebase-optimized-for-each-target"));
  for (const section of ["test-a-rule-across-several-prices", "keep-a-rule-during-a-fix", "check-the-cart-with-rattle"]) {
    assert.ok(full.toLowerCase().replaceAll(" ", "-").includes("##-" + section + "\n"));
  }
  assert.ok(full.includes("https://github.com/blastoinc/blasto/actions/workflows/rattle.yml"));
  assert.ok(full.includes("### Put a price in a table"));
  assert.ok(rendered.includes('href="/cloudflare/"'));
  // Keep the same links, order and GitHub button on every page with a main menu.
  const header = html => html.match(/<header class="wrap">[\s\S]*?<\/header>/)[0]
    .replaceAll('href="#', 'href="/#').replace(' aria-current="page"', "");
  for (const page of ["cloudflare/index.html", "docs/index.html", "contact/index.html", "updates/index.html", "blog/index.html", "blog/the-last-table/index.html"]) {
    assert.equal(header(asset(page)), header(rendered), "Main navigation differs on " + page);
  }
  assert.ok(projects.includes("Blasto Vibe") && projects.includes("Planned"));
  assert.match(projects, /bring your own AI/i);
  const vibe = projects.slice(projects.indexOf('id="vibe"'));
  for (const phrase of ["your own account", "Deploy to Cloudflare", "Docker"]) {
    assert.ok(vibe.includes(phrase) && read("GOALS.md").includes(phrase), phrase);
  }
  // The selector uses the same invented restaurant tasks as the offline rehearsal.
  const tasks = [...vibe.matchAll(/<div class="vibe-task"><strong>([^<]+)<\/strong><span>([^<]+)<\/span>/g)];
  const { rehearse } = await import("../ai/vibe.mjs");
  const { dependencies } = rehearse("steakhouse").view;
  assert.deepEqual(tasks.map(row => row.slice(1)), dependencies.map(row =>
    [row.task, row.service + " · " + (row.status === "connected" ? "Connected" : "Suggested")]));
  for (const { secretReferences } of dependencies) {
    for (const { label } of secretReferences) assert.ok(vibe.includes(label));
  }
  assert.ok(vibe.includes("ai#review-an-apps-services"));
  assert.deepEqual([...vibe.matchAll(/name="vibe-task" id="vibe-([a-z]+)"( checked)?>/g)]
    .map(row => [row[1], Boolean(row[2])]), [["develop", false], ["build", true], ["deploy", false]]);
  assert.ok(header(rendered).includes('href="/updates/"') && header(rendered).includes('href="/#projects"'));
  assert.ok(rendered.includes('href="#repair"'));
  for (const [source, page] of [["contact", "contact/index.html"], ["missing", "404.html"]]) {
    blasto("build", join(root, "website", source + ".blasto"), "--target", "wasm32-wasip1", "-o", source + ".wasm");
    const wasm = execFileSync(process.execPath, ["--no-warnings", join(root, "tests/wasi.mjs"), source + ".wasm"], options);
    assert.equal(wasm, asset(page), "Native and WASI output for " + page);
  }
  const readerFile = join(root, "website/docs.blasto");
  blasto("build", readerFile, "--target", "wasm32-wasip1", "-o", "docs.wasm");
  const renderReference = input => execFileSync(process.execPath,
    ["--no-warnings", join(root, "tests/wasi.mjs"), "docs.wasm"],
    { ...options, input, maxBuffer: 4 * 1024 * 1024 });
  const referenceHTML = asset("docs/index.html");
  assert.equal(renderReference(full), referenceHTML);
  assert.ok(referenceHTML.includes('id="check-a-spec-offline"'));
  const markup = renderReference("# Contents\n## e & <b>\n## e & <b>\n[no](javascript:x) [ok](https://example.com/?a=1&b=2)\n");
  for (const id of ["contents-2", "e-b", "e-b-2"]) assert.ok(markup.includes('id="' + id + '"'), id);
  assert.ok(markup.includes("&lt;b&gt;") && !markup.includes('href="javascript:'));
  assert.ok(markup.includes('href="https://example.com/?a=1&amp;b=2"'));
  const article = asset("blog/the-last-table/index.html");
  const archive = asset("blog/index.html");
  const blog = join(root, "website/blog.blasto");
  const storyRows = JSON.parse(read("website/blog/the-last-table.json"));
  for (const page of [article, archive]) {
    assert.ok(page.includes(storyRows[0].title) && page.includes('href="/vibe/blog.css"'));
    assert.ok(page.includes('src="/vibe/dinner.jpg"') && !page.includes("<script"));
    assert.equal(page.match(/<h1[ >]/g).length, 1);
  }
  for (const page of [archive, rendered]) assert.ok(page.includes('href="/blog/the-last-table/"'));
  assert.equal(article.match(/class="moment"/g).length, 8);
  assert.equal(article.match(/A5 Wagyu striploin/g).length, 2);
  assert.equal(article.match(/<strong>1<\/strong> confirmation\./g).length, 2);
  assert.ok(article.includes("Blasto Spec") && article.includes("Blasto AI") && article.includes("Blasto Vibe"));
  assert.equal(JSON.parse(blasto("test", blog, "--json")).ok, true);
  blasto("build", blog, "--target", "wasm32-wasip1", "-o", "blog.wasm");
  const renderBlog = (format, data) => execFileSync(process.execPath,
    ["--no-warnings", join(root, "tests/wasi.mjs"), "blog.wasm", format],
    { ...options, stdio: "pipe", input: JSON.stringify(data) });
  assert.equal(renderBlog("article", storyRows), article);
  const posts = readPosts(join(root, "website/blog/posts"));
  const index = summaries(JSON.stringify(storyRows), posts);
  assert.equal(renderBlog("index", index), archive);
  const samplePosts = [
    { day: "2027-02-01", slug: "a-new-menu", source: '[{"title":"Tea & toast","story":"<b>Breakfast</b>","pr":1}]' },
    { day: "2027-01-05", slug: "hours", source: '[{"title":"Opening hours","story":"At nine","pr":2}]' },
  ];
  const links = summaries(JSON.stringify(storyRows), samplePosts);
  const samplePage = renderBlog("index", links);
  assert.ok(samplePage.includes("Tea &amp; toast") && samplePage.includes("&lt;b&gt;Breakfast&lt;/b&gt;"));
  assert.deepEqual([...samplePage.matchAll(/<h2><a href="([^"]+)"/g)].map(m => m[1]),
    ["/blog/the-last-table/", "/blog/a-new-menu/", "/blog/hours/"]);
  assert.throws(() => renderBlog("index", []));
  assert.throws(() => renderBlog("index", [links[0], { ...links[1], slug: "../path" }]));
  for (const { slug, day } of posts) {
    const html = asset("blog/" + slug + "/index.html");
    assert.equal(header(html), header(rendered));
    assert.ok(html.includes('datetime="' + day + '"') && archive.includes('href="/blog/' + slug + '/"'));
  }
  for (const text of ["Facebook group", "Cloudflare", "OpenTable", "Google Business Profile", "Flutter", "Codemagic", "TestFlight", "Google Play"]) {
    assert.ok(article.includes(text), "Missing service or milestone " + text);
  }
  assert.equal(article.match(/class="connection-demo"/g).length, 2);
  assert.ok(article.includes("Show Reserve.") && article.includes("Allow this private test build."));
  const blogSample = storyRows.map(row => ({ ...row, title: '"><script>bad()</script>', tech: '<b>food</b>' }));
  const escapedBlog = renderBlog("article", blogSample);
  assert.ok(!escapedBlog.includes("<script>") && !escapedBlog.includes("<b>food") && escapedBlog.includes("&lt;script&gt;"));
  const special = storyRows.map(row => ({ ...row, title: "Tea & Cake", when: "Tea < 5", tech: "A & B" }));
  for (const format of ["index", "article"]) {
    const page = renderBlog(format, format === "article" ? special : summaries(JSON.stringify(special), []));
    assert.ok(page.includes("Tea &amp; Cake") && !page.includes("Tea &amp;amp; Cake"));
    assert.ok(page.includes("Tea &lt; 5") && !page.includes("Tea < 5"));
  }
  for (const input of [[], storyRows.slice(1), storyRows.map(row => ({ ...row, title: " " })), [{ ...storyRows[0], tech: 2 }, ...storyRows.slice(1)]]) {
    assert.throws(() => renderBlog("article", input));
  }
  assert.throws(() => renderBlog("other", storyRows));
  const daily = join(root, "website/updates.blasto");
  const entries = prepareUpdates(read("website/updates.json"));
  const journal = asset("updates/index.html");
  const rss = asset("updates/feed.xml");
  for (const page of [rendered, journal]) {
    assert.ok(page.includes('type="application/rss+xml" href="/updates/feed.xml"'));
    const title = page.match(/<title>([^<]+)<\/title>/)[1];
    assert.ok(page.includes('property="og:title" content="' + title + '"'));
  }
  assert.ok(journal.includes('href="/updates/" aria-current="page"'));
  assert.ok(journal.includes('href="/updates/updates.css"') && asset("updates/updates.css").length);
  assert.ok(!journal.includes("<script") && journal.includes('href="/updates/feed.xml"'));
  assert.ok(rss.startsWith('<?xml version="1.0" encoding="UTF-8"?>') && rss.endsWith("</rss>\n"));
  assert.deepEqual([...journal.matchAll(/<article id="day-([^"]+)"/g)].map(m => m[1]), entries.map(e => e.day));
  assert.deepEqual([...rss.matchAll(/<guid isPermaLink="true">([^<]+)</g)].map(m => m[1]),
    entries.map(e => "https://blasto.dev/updates/" + e.day + "/"));
  for (const { day, label, rfc, pr } of entries) {
    const path = "/updates/" + day + "/";
    assert.ok(journal.includes('<a href="' + path + '"><time datetime="' + day + '">' + label + '</time>'));
    const page = asset("updates/" + day + "/index.html");
    assert.ok(page.includes('rel="canonical" href="https://blasto.dev' + path + '"'));
    assert.ok(page.includes('property="og:url" content="https://blasto.dev' + path + '"'));
    assert.ok(page.includes('href="/updates/">← All daily updates</a>'));
    const cardTitle = page.match(/<title>([^<]+)<\/title>/)[1];
    assert.ok(page.includes('property="og:title" content="' + cardTitle + '"'));
    assert.ok(page.includes('href="https://github.com/blastoinc/blasto/pull/' + pr + '"'));
    assert.equal(page.match(/<article /g).length, 1);
    assert.ok(journal.includes('href="https://github.com/blastoinc/blasto/pull/' + pr + '"'));
    assert.ok(rss.includes("<pubDate>" + rfc + "</pubDate>"));
  }
  assert.deepEqual(JSON.parse(blasto("test", daily, "--json")).ok, true);
  blasto("build", daily, "--release", "--target", "wasm32-wasip1", "-o", "daily.wasm");
  const renderDaily = (format, rows) => execFileSync(process.execPath,
    ["--no-warnings", join(root, "tests/wasi.mjs"), "daily.wasm", format],
    { ...options, maxBuffer: 4 * 1024 * 1024, input: JSON.stringify(rows) });
  assert.equal(renderDaily("html", entries), journal, "Native and WASI daily pages must match");
  assert.equal(renderDaily("rss", entries), rss, "Native and WASI feeds must match");
  assert.equal(renderDaily("note", entries.slice(0, 1)), asset("updates/" + entries[0].day + "/index.html"));
  const sampleUpdate = [{ ...entries[0], title: "Tea & Cake", summary: "<b>Tea & Cake</b>" }];
  assert.ok(renderDaily("html", sampleUpdate).includes("<p>&lt;b&gt;Tea &amp; Cake&lt;/b&gt;</p>"));
  const note = renderDaily("note", sampleUpdate);
  assert.ok(note.includes('property="og:title" content="Tea &amp; Cake — Blasto"'));
  assert.ok(note.includes('property="og:description" content="&lt;b&gt;Tea &amp; Cake&lt;/b&gt;"'));
  const sampleXml = renderDaily("rss", sampleUpdate);
  assert.ok(sampleXml.includes("<title>Tea &amp; Cake</title>"));
  assert.ok(sampleXml.includes("<description>&amp;lt;b&amp;gt;Tea &amp;amp; Cake&amp;lt;/b&amp;gt;</description>"));
  const guide = join(root, "website/cloudflare.blasto");
  blasto("build", guide, "--release", "--target", "wasm32-wasip1", "-o", "guide.wasm");
  const guideHtml = execFileSync(process.execPath, ["--no-warnings", join(root, "tests/wasi.mjs"), "guide.wasm"], options);
  assert.equal(guideHtml, asset("cloudflare/index.html"), "Native and WASI Cloudflare guides must match");
  for (const page of [home, guide, daily]) {
    assert.deepEqual(JSON.parse(blasto("test", page, "--target", "wasm32-wasip1", "--json")).ok, true);
  }
  assert.deepEqual(JSON.parse(blasto("test", guide, "--json")).ok, true);
  assert.ok(guideHtml.includes("{{ message }}"));
  assert.ok(guideHtml.includes("&lt;p&gt;Good morning&lt;/p&gt;"));
  const example = guideHtml.match(/<pre><code>([\s\S]*?)<\/code><\/pre>/)[1]
    .replaceAll("&lt;", "<").replaceAll("&gt;", ">").replaceAll("&quot;", '"');
  assert.ok(guideHtml.includes('id="browser-example"'));
  assert.ok(guideHtml.includes('id="own-hosting"'));
  assert.ok(guideHtml.includes("--emit=cgi"));
  assert.ok(asset("docs/web.md").includes("## Use CGI on shared hosting\n"));
  assert.ok(guideHtml.includes("shop.seating(5)"));
  assert.ok(guideHtml.includes("--emit=browser --function seating"));
  assert.ok(asset("docs/cli.md").includes("## Call Blasto from JavaScript\n"));
  const rows = join(root, "examples/browser/client/rows.blasto");
  const quote = join(root, "examples/browser/server/quote.blasto");
  for (const source of [rows, quote]) {
    blasto("test", source);
    blasto("test", source, "--target", "wasm32-wasip1");
  }
  blasto("build", rows, "--emit=browser", "--function", "seating", "--release", "-o", "seat-kit");
  const { Blasto } = await import(pathToFileURL(join(cwd, "seat-kit/blasto.mjs")).href);
  const shop = await Blasto.load(new WebAssembly.Module(readFileSync(join(cwd, "seat-kit/program.wasm"))));
  assert.equal(shop.seating(4), "One row");
  assert.equal(shop.seating(5), "Two rows");
  const greetingProgram = read("website/greeting.blasto");
  const [handler, sample] = example.trim().split("\n\n");
  assert.ok(greetingProgram.includes(handler) && greetingProgram.includes(sample), "Show the deployed greeting code");
  for (const path of ["/cloudflare/guide.js", "/cloudflare/guide.css", "/api/greeting"]) {
    assert.ok(guideHtml.includes(path), path);
  }
  const programs = [...full.matchAll(/^```blasto\n([\s\S]*?\n)```\n\n```output\n([\s\S]*?\n)```$/gm)];
  assert.ok(programs.length > 0);
  assert.equal(programs.length, full.match(/^```blasto$/gm).length, "Every example needs an output block");
  assert.ok(programs.some(([, code]) => code === read("examples/products.blasto")), "Keep the record example in sync");
  assert.ok(programs.some(([, code]) => code === read("examples/tea.blasto")), "Keep the record helper example in sync");
  assert.ok(programs.some(([, code]) => code === read("examples/groceries.blasto")), "Keep the growable list example in sync");
  assert.ok(programs.some(([, code]) => code === read("examples/reload.blasto")), "Keep the JSON reader example in sync");
  assert.ok(programs.some(([, code]) => code === read("examples/menu.blasto")), "Keep the menu guide in sync");
  assert.ok(programs.some(([, code]) => code === read("examples/first-item.blasto")), "Keep the damaged list example in sync");
  assert.ok(programs.some(([, code]) => code === read("examples/remove-item.blasto")), "Keep the failed edit example in sync");
  const emptyCart = read("examples/empty-cart.blasto");
  assert.ok(programs.some(([, code]) => code === emptyCart), "Keep the range example in sync");
  const help = blasto("--help");
  assert.ok(help.includes("doc --builtins"));
  assert.equal(asset("docs/builtins.json"), blasto("doc", "--builtins", "--json"));
  assert.equal(asset("docs/syntax-v2.json"), read("verification/syntax/v2.json"));
  const total = JSON.parse(asset("docs/syntax-v2.json")).accept.find(item => item.name === "total");
  const first = programs[0];
  assert.equal(first[1], total.source.join("\n") + "\n", "Keep the first program in sync with the syntax suite");
  assert.equal(first[2], total.stdout);
  assert.ok(asset("docs/quickstart.md").includes("blasto run main.blasto -- " + total.args.join(" ")));
  const grammar = asset("docs/blasto.ebnf");
  assert.ok(asset("docs/syntax.md").includes(grammar) && grammar.includes("param   = "));
  const rules = new Set([...grammar.matchAll(/^(\w+) +=/gm)].map(m => m[1]));
  for (const name of grammar.replace(/"[^"]*"|\?[^?]*\?/g, "").match(/\w+/g)) {
    assert.ok(rules.has(name), "Missing grammar rule " + name);
  }
  assert.ok(programs.some(([, code]) => code === read("examples/prices.blasto")));
  assert.ok(programs.some(([, code]) => code === read("examples/guest-names.blasto")));
  assert.ok(full.includes("### Reuse a helper on a list\n"));

  assert.ok(programs.some(([, code]) => code === read("examples/pick-snack.blasto")));
  assert.ok(asset("index.html").includes('href="/docs/#find-a-snack-within-budget"'));
  assert.ok(full.includes("### Find a snack within budget\n"));
  assert.ok(asset("llms.txt").includes("array.find"));
  assert.ok(asset("llms.txt").includes("array.findLast"));
  assert.ok(grammar.includes('import  = "import"'));
  assert.ok(full.includes("### Import a local calculation\n"));
  for (const guide of ["llms.txt", "llms-short.txt"]) {
    assert.ok(asset(guide).includes(read("examples/market/main.blasto").split("\n")[0]));
  }
  assert.ok(programs.some(([, code]) => code === read("examples/seat-numbers.blasto")));
  assert.ok(grammar.includes('print   = "console.log" "(" expr { "," expr } ")"'));
  assert.ok(asset("llms.txt").includes('console.log("Stop ", number)'));
  assert.ok(grammar.includes('range_test = "test.each"'));
  assert.ok(grammar.includes('limit_name = "(" "const" name ")"'));
  assert.ok(asset("llms.txt").includes("else (const tooBig)"));
  for (const guide of ["llms.txt", "llms-short.txt"]) assert.ok(asset(guide).includes("for (let i = 0; i < "));
  assert.ok(asset("index.html").includes('href="/docs/#count-a-guest-list"'));
  assert.ok(asset("index.html").includes('href="/docs/#read-a-number-from-text"'));
  assert.ok(asset("docs/syntax.md").includes("examples/expenses.blasto"));
  const card = read("docs/language/agent-card.md").trim();
  assert.ok(asset("llms.txt").includes(card));
  const [, snippet, result] = card.match(/^```blasto\n([\s\S]*?\n)```\n\n```output\n([\s\S]*?\n)```$/m);
  writeFileSync(join(cwd, "agent.blasto"), snippet);
  assert.equal(blasto("run", "agent.blasto", "--", "Sam", "2"), result);
  blasto("build", "agent.blasto", "--target", "wasm32-wasip1", "-o", "agent.wasm");
  assert.equal(execFileSync(process.execPath, ["--no-warnings", join(root, "tests/wasi.mjs"), "agent.wasm", "Sam", "2"], options), result);
  for (const part of ["test.each(0, 16, price =>", "--expect", "--extra-tests"]) {
    assert.ok(help.includes(part));
  }
  assert.ok(asset("llms.txt").includes("examples/empty-cart.blasto"));
  writeFileSync(join(cwd, "empty-cart.blasto"), emptyCart);
  for (const flags of [[], ["--target", "wasm32-wasip1"]]) {
    assert.equal(blasto("test", "empty-cart.blasto", ...flags), "17 passed, 0 failed\n");
  }
  const checkList = ["run", join(root, "examples/check-list.blasto"), "--save-as", "checked.json"];
  const broken = spawnSync(compiler, checkList, { ...options, input: "[" });
  assert.equal(broken.status, 1);
  assert.equal(broken.stderr.trim(), "Check your list.");
  assert.equal(broken.stdout, "");
  assert.ok(asset("docs/cli.md").includes(broken.stderr.trim()));
  const large = spawnSync(compiler, checkList, { ...options, input: JSON.stringify(Array(1025).fill("Milk")) });
  assert.equal(large.status, 1);
  assert.equal(large.stderr.trim(), "Try a smaller list.");
  assert.equal(large.stdout, "");
  assert.ok(asset("docs/cli.md").includes(large.stderr.trim()));
  execFileSync(compiler, checkList, { ...options, input: "[]" });
  assert.equal(readFileSync(join(cwd, "checked.json"), "utf8"), "[]\n");
  const shopping = join(root, "examples/shopping/list.blasto");
  blasto("test", shopping);
  blasto("test", shopping, "--target", "wasm32-wasip1");
  const shoppingPage = join(root, "examples/shopping/page.blasto");
  assert.ok(blasto("run", shoppingPage, "--", "true").includes("<title>Shopping list · Market day</title>"));
  assert.ok(blasto("run", shoppingPage, "--", "false").includes("<h1>Shopping list</h1>"));
  blasto("build", shopping, "--emit=browser", "--function", "item", "--release", "-o", "groceries");
  const groceries = await import(pathToFileURL(join(cwd, "groceries/blasto.mjs")).href);
  const groceryModule = new WebAssembly.Module(readFileSync(join(cwd, "groceries/program.wasm")));
  const list = await groceries.Blasto.load(groceryModule);
  assert.deepEqual(JSON.parse(list.item(" Milk ", true)), { name: "Milk", bought: true });
  const products = join(root, "examples/products.blasto");
  assert.deepEqual(JSON.parse(blasto("doc", products, "--json")).records, [
    { name: "Product", line: 1, fields: [{ name: "name", type: "string" }, { name: "price", type: "u32" }] }
  ]);
  assert.ok(programs.some(([, code]) => code === read("examples/totals.blasto")), "Keep the namespace example in sync");
  assert.ok(programs.some(([, code]) => code === read("examples/shops.blasto")), "Keep the HTML template example in sync");
  assert.ok(programs.some(([, code]) => code === read("examples/affordable.blasto")), "Keep the menu loop example in sync");
  assert.ok(programs.some(([, code]) => code === read("examples/tickets.blasto")), "Keep the doc example in sync");
  assert.ok(programs.some(([, code]) => code.includes("i < prices.length") && code.includes("prices[i]")));
  assert.ok(programs.some(([, code]) => code.includes("/// test(seats(")));
  const greeting = JSON.parse(asset("docs/routes.json")).functions.find(f => f.name === "hello").route;
  assert.ok(programs.some(([, code]) => code.includes('@GET("/"')), "Include a working greeting route");
  for (const [i, [, code, expected]] of programs.entries()) {
    const file = "example-" + (i + 1) + ".blasto";
    writeFileSync(join(cwd, file), code);
    assert.deepEqual(JSON.parse(blasto("check", file, "--json")), { ok: true }, file);
    const args = i === 0 ? total.args : [];
    assert.equal(blasto("run", file, "--", ...args), expected, file);
    blasto("build", file, "--release", "--target", "wasm32-wasip1", "-o", "example.wasm");
    const stdout = execFileSync(process.execPath, ["--no-warnings", join(root, "tests/wasi.mjs"), "example.wasm", ...args], options);
    assert.equal(stdout, expected, file + " (WASI)");
    if (code.includes('@GET("/"')) {
      const { functions } = JSON.parse(blasto("doc", file, "--json"));
      assert.deepEqual(functions.find(f => f.name === "hello").route, greeting);
    }
    if (/^test(?:\.each)?\(/m.test(code)) assert.equal(JSON.parse(blasto("test", file, "--json")).ok, true);
    const examples = code.match(/^\s*\/\/\/ test\(/gm);
    if (examples) {
      for (const target of [[], ["--target", "wasm32-wasip1"]]) {
        const result = JSON.parse(blasto("test", file, "--doc", "--json", ...target));
        assert.equal(result.tests, examples.length);
        assert.equal(result.ok, true);
      }
    }
  }

  const shortPrograms = [...asset("llms-short.txt").matchAll(/^```blasto\n([\s\S]*?\n)```$/gm)];
  assert.equal(shortPrograms.length, 2);
  for (const [i, args, expected] of [[0, ["Jo", "2"], "Hello Jo\n6\n"], [1, ["6"], "8\n"]]) {
    writeFileSync(join(cwd, "agent.blasto"), shortPrograms[i][1]);
    assert.equal(blasto("run", "agent.blasto", "--", ...args), expected);
    blasto("build", "agent.blasto", "--target", "wasm32-wasip1", "-o", "agent.wasm");
    assert.equal(execFileSync(process.execPath,
      ["--no-warnings", join(root, "tests/wasi.mjs"), "agent.wasm", ...args], options), expected);
  }

  for (const [name, file] of [["text", "text"], ["read", "reading"], ["examples", "cards"]]) {
    const guide = asset("llms-" + name + ".txt");
    assert.equal(guide, read("src/agent/" + file + ".txt"));
    assert.equal(guide, JSON.parse(blasto("doc", "--agent=" + name, "--json")).guide);
  }
  const textExamples = [...asset("llms-text.txt").matchAll(/^```blasto\n([\s\S]*?\n)```$/gm)];
  const textInputs = [
    [[" osLo "], "OSLO\n"], [["Oslo", "7"], "OSLO stop 7\n"],
    [["Blue Sky", "Sky"], "true\n"], [["/shop"], "Yes\n"],
    [["Red tea", "Red", "Green"], "Green tea\n"], [["Two words"], "2\n"],
  ];
  assert.equal(textExamples.length, textInputs.length);
  const readingExamples = [...asset("llms-read.txt").matchAll(/^Example:\n(function main\([\s\S]*?\n}\n)([\s\S]*?)Output:\n([\s\S]*?\n)\n/gm)];
  assert.equal(readingExamples.length, 2);
  const checks = textExamples.map(([, code], i) => [code, ...textInputs[i]]);
  const experimentalGuide = asset("llms-examples.txt");
  const promptExamples = [...experimentalGuide.matchAll(/^```blasto\n([\s\S]*?\n)```$/gm)];
  assert.equal(promptExamples.length, 4);
  for (const [index, args, expected] of [
    [0, [" Cafe ", "ab"], "Cafe #AB\n"],
    [1, ["MINT", "2"], "Name mint\nCount 2\n"],
    [2, ["2"], "Closed\n"],
    [2, ["3"], "Open\n"],
    [3, ["Trees", "3"], "Trees 60\n"],
  ]) checks.push([promptExamples[index][1], args, expected]);
  for (const [, code, inputs, expected] of readingExamples) {
    const args = inputs.trim().split("\n").map(line => String(JSON.parse(line.split(" = ")[1])));
    checks.push([code, args, expected]);
  }
  for (const [code, args, expected] of checks) {
    writeFileSync(join(cwd, "guide.blasto"), code);
    assert.equal(blasto("run", "guide.blasto", "--", ...args), expected);
    blasto("build", "guide.blasto", "--target", "wasm32-wasip1", "-o", "guide.wasm");
    assert.equal(execFileSync(process.execPath,
      ["--no-warnings", join(root, "tests/wasi.mjs"), "guide.wasm", ...args], options), expected);
  }

  const api = JSON.parse(asset("docs/tickets.json"));
  assert.equal(api.ok, true);
  assert.equal(api.schema, "blasto.doc.v1");
  assert.deepEqual(api.functions.map(f => f.name), ["seats", "main"]);
  for (const fn of api.functions) {
    assert.ok(fn.description && asset("docs/tickets.md").includes(fn.signature));
  }
  const snippets = [...full.matchAll(/^```json\n([\s\S]*?\n)```$/gm)].map(([, text]) => JSON.parse(text));
  writeFileSync(join(cwd, "tickets.blasto"), read("examples/tickets.blasto"));
  const affected = JSON.parse(blasto("doc", "tickets.blasto", "--affected", "seats", "--json"));
  assert.deepEqual(affected.callers.map(c => c.name), ["main"]);
  assert.deepEqual(affected.tests.map(t => t.number), [1, 2]);
  const cartFile = join(root, "examples/migration/cart.blasto");
  const cartUses = ["doc", cartFile, "--affected", "total"];
  assert.ok(asset("docs/documentation.md").includes("\n```output\n" + blasto(...cartUses) + "```"), "Keep the cart report in sync");
  const cartInfo = JSON.parse(blasto(...cartUses, "--json"));
  assert.deepEqual(cartInfo.direct_callers, ["checkout"]);
  assert.deepEqual(cartInfo.routes, [{ method: "GET", path: "/cart", handler: "checkout", line: 7 }]);
  const web = join(root, "examples/web.blasto");
  const openapi = JSON.parse(blasto("doc", web, "--openapi"));
  const worker = JSON.parse(blasto("doctor", "--target=cloudflare-workers", web, "--json"));
  assert.equal(openapi.openapi, "3.1.0");
  assert.deepEqual(worker.routes.map(r => r.path).sort(), Object.keys(openapi.paths).sort());
  assert.deepEqual(Object.keys(openapi.paths).sort(), ["/", "/price"]);
  const before = read("examples/repair/seats.blasto");
  const replacement = JSON.parse(read("examples/repair/seats-reply.json")).replace;
  writeFileSync(join(cwd, "before.blasto"), before);
  writeFileSync(join(cwd, "after.blasto"), before.replace("return guests;", "return " + replacement + ";"));
  const diff = JSON.parse(blasto("diff", "before.blasto", "after.blasto", "--only-body", "seats", "--json"));
  assert.equal(diff.only_body, "seats");
  assert.equal(diff.tests_changed, false);
  assert.equal(diff.api_changed, false);
  assert.deepEqual(snippets.find(obj => obj.coverage),
    JSON.parse(blasto("test", "tickets.blasto", "--coverage", "--json")));
  const reply = snippets.find(obj => obj.id === "seats.inputs");
  const suggest = ["suggest-tests", "tickets.blasto", "--function", "seats"];
  assert.equal(reply.rev, JSON.parse(blasto(...suggest, "--json")).rev);
  writeFileSync(join(cwd, "inputs.json"), JSON.stringify(reply));
  assert.deepEqual(JSON.parse(blasto(...suggest, "--reply", "inputs.json", "--json")).suggestions,
    ["test(seats(2, 0) === ?);"]);
  assert.deepEqual(snippets.find(obj => obj.path === "/"), greeting);
  const messages = snippets.filter(obj => obj.message && !obj.code);
  assert.equal(messages.length, 2);
  for (const msg of messages) assert.deepEqual(msg, { message: "Hello, Blasto!" });
  const php = asset("docs/migration.md").match(/^```php\n([\s\S]*?\n)```$/m)[1];
  assert.equal(php, read("examples/migration/add.php"));
  const imported = blasto("import", "php", join(root, "examples/migration/add.php"), "--json");
  assert.deepEqual(snippets.find(obj => obj.schema === "blasto.import.v1"), JSON.parse(imported));
  writeFileSync(join(cwd, "bad.blasto"), "function main(): void { console.log(?); }\n");
  const bad = spawnSync(compiler, ["check", "bad.blasto", "--json"], options);
  assert.equal(bad.status, 1);
  assert.deepEqual(snippets.find(obj => obj.code === "parse"), JSON.parse(bad.stdout));
  writeFileSync(join(cwd, "bad.blasto"), "function main(): void { const seats = 4 console.log(seats); }\n");
  const guest = 'function main(): void { const name = "Sam"; console.log(name.upper()); }';
  assert.ok(asset("docs/cli.md").includes(guest));
  writeFileSync(join(cwd, "guests.blasto"), guest);
  const suggestArgs = ["check", "guests.blasto", "--json", "--suggest"];
  const suggestion = spawnSync(compiler, suggestArgs, options);
  assert.equal(suggestion.status, 1);
  const preview = JSON.parse(suggestion.stdout);
  const { edits } = preview;
  assert.deepEqual(snippets.find(obj => obj.edits), { edits });
  assert.equal(readFileSync(join(cwd, "guests.blasto"), "utf8"), guest);
  const [{ start, end, replace }] = edits;
  const fixed = guest.slice(0, start) + replace + guest.slice(end);
  assert.equal(fixed, guest.replace("name.upper()", "name.toUpperCase()"));
  const saveArgs = [...suggestArgs, "--save-as", "fixed.blasto"];
  assert.ok(asset("docs/cli.md").includes("target/release/blasto " + saveArgs.join(" ")));
  const saved = spawnSync(compiler, saveArgs, options);
  assert.equal(saved.status, 1);
  assert.deepEqual(JSON.parse(saved.stdout), { ...preview, saved_copy: "fixed.blasto" });
  assert.equal(readFileSync(join(cwd, "guests.blasto"), "utf8"), guest);
  assert.equal(readFileSync(join(cwd, "fixed.blasto"), "utf8"), fixed);
  assert.equal(blasto("run", "fixed.blasto").trim(), "SAM");
  const missing = spawnSync(compiler, ["check", "bad.blasto", "--json"], options);
  assert.equal(missing.status, 1);
  const { hint, docs } = JSON.parse(missing.stdout);
  assert.ok(hint.includes(";"));
  assert.ok(docs.endsWith("/docs/ERROR_HELP.md#missing-semicolon"));
  assert.ok(asset("docs/error-help.md").includes("## Missing semicolon\n"));
  for (const [command, file, name, reply] of [
    ["replay", "cart.blasto", "total", "repair/cart-reply.json"],
    ["generate", "generation/quote.blasto", "quote", "generation/reply.json"],
  ]) {
    const request = blasto(command, join(root, "examples", file), "--function", name, "--json");
    const examples = snippets.filter(obj => obj.id === name + ".body");
    assert.deepEqual(examples, [JSON.parse(request), JSON.parse(read("examples/" + reply))]);
  }
  for (const path of ["index.html", "docs/index.html", "404.html"]) {
    assert.ok(asset(path).includes('href="/contact/"'), path + " must link to project contact");
  }
  const contact = asset("contact/index.html");
  for (const expected of ["Christopher Muench", 'href="https://blasto.dev"', 'href="https://github.com/blastoinc/blasto/issues"']) {
    assert.ok(contact.includes(expected), "Missing project contact detail");
  }
  console.log(programs.length + " documented programs match native and WASI output. JSON examples match the CLI.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
