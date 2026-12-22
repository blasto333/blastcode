import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { checkBlogOutput, readPosts } from "./posts.mjs";

// An introduction and two sections. The story and PR numbers are invented.
const rows = [
  { title: "Can two friends sit together?", story: "A class has one seat left. Two friends arrive together.", pr: 41 },
  { title: "Count people", story: "The teacher enters two guests in one booking. The pair needs two seats.", pr: 42 },
  { title: "Keep the last seat open", story: "The pair joins the waiting list. A solo guest can still take the seat.", pr: 43 },
];
const day = "2024-02-29";
const slug = "one-seat-left";
const source = JSON.stringify(rows, null, 2) + "\n";
const duplicate = source.replace('"pr": 41', '"pr": 40, "pr": 41');
const badSlugs = ["", "Bad", "a--b", "-start", "end-", "a_b", "..", "é", "a".repeat(71)];
const badDays = ["0000-01-01", "2024-13-01", "2024-01-32", "2024-2-01", "2024-01-xx"];

function checkFiles(cwd) {
  const dir = join(cwd, "posts");
  mkdirSync(dir);
  assert.deepEqual(readPosts(dir), []);
  writeFileSync(join(dir, "README.md"), "Writing guide");
  writeFileSync(join(dir, "2024-02-28-earlier.json"), duplicate);
  writeFileSync(join(dir, day + "-" + slug + ".json"), source.replaceAll("\n", "\r\n"));
  assert.deepEqual(readPosts(dir), [
    { day, slug, source },
    { day: "2024-02-28", slug: "earlier", source: duplicate },
  ]);

  // Keep the two valid posts in place so a repeated slug on another date fails.
  for (const name of [
    "2024-03-01-one-seat-left.json", "2023-02-29-post.json", "2024-04-31-post.json",
    "post.json", day + "-the-last-table.json", day + "-%2fpost.json",
    ...badSlugs.map(value => day + "-" + value + ".json"),
    ...badDays.map(value => value + "-post.json"),
  ]) {
    const path = join(dir, name);
    writeFileSync(path, source);
    assert.throws(() => readPosts(dir), name);
    rmSync(path);
  }
  const path = join(dir, day + "-another.json");
  writeFileSync(path, source.padEnd(32769));
  assert.throws(() => readPosts(dir), "Post exceeds 32 KiB");
  rmSync(path);
  mkdirSync(path);
  assert.throws(() => readPosts(dir), "Directory with a post filename");
  rmSync(path, { recursive: true });
  writeFileSync(join(cwd, "outside.json"), source);
  symlinkSync(join(cwd, "outside.json"), path);
  assert.throws(() => readPosts(dir), "Symlink to a valid post outside the directory");
}

function checkOutput(cwd) {
  const dir = join(cwd, "output");
  checkBlogOutput(dir, []);
  mkdirSync(dir);
  const path = join(dir, slug);
  mkdirSync(path);
  assert.throws(() => checkBlogOutput(dir, []), "Stale article");
  checkBlogOutput(dir, [{ slug }]);
  const index = join(path, "index.html");
  writeFileSync(index, "Reviewed article");
  checkBlogOutput(dir, [{ slug }]);
  const link = join(cwd, "linked");
  symlinkSync(dir, link);
  assert.throws(() => checkBlogOutput(link, [{ slug }]));
  symlinkSync(path, join(dir, "the-last-table"));
  assert.throws(() => checkBlogOutput(dir, [{ slug }]));
  rmSync(join(dir, "the-last-table"));
  rmSync(index);
  symlinkSync(join(cwd, "outside.json"), index);
  assert.throws(() => checkBlogOutput(dir, [{ slug }]));
}

function checkArticle(cwd) {
  const root = fileURLToPath(new URL("../", import.meta.url));
  const compiler = join(root, "target/release/blasto");
  const file = join(root, "website/post.blasto");
  const native = join(cwd, "post");
  const options = { cwd, encoding: "utf8", stdio: "pipe" };
  execFileSync(compiler, ["build", file, "-o", native], options);
  execFileSync(compiler, ["build", file, "--target", "wasm32-wasip1", "-o", "post.wasm"], options);
  const runNative = (input, args) => execFileSync(native, args, { ...options, input });
  const runWasi = (input, args) => execFileSync(process.execPath,
    ["--no-warnings", join(root, "tests/wasi.mjs"), "post.wasm", ...args], { ...options, input });
  function render(input) {
    const page = runNative(input, [slug, day]);
    assert.equal(runWasi(input, [slug, day]), page, "Native and WASI articles must match");
    return page;
  }

  const page = render(source);
  assert.ok(!page.includes("post-resources"));
  const foreman = readPosts(join(root, "website/blog/posts")).find(post => post.slug === "agent-foreman");
  const args = [foreman.slug, foreman.day];
  const article = runNative(foreman.source, args);
  assert.equal(runWasi(foreman.source, args), article);
  const resources = [
    ["https://foreman.blasto.dev/", "Watch the demo"],
    ["https://github.com/blasto333/agent-foreman", "Read the setup guide"],
  ];
  const nav = article.match(/<nav class="post-resources"[^>]*>([\s\S]+?)<\/nav>/);
  assert.ok(nav);
  const links = [...nav[1].matchAll(/<a href="([^"]+)">([^<]+)<\/a>/g)];
  assert.deepEqual(links.map(([, href, text]) => [href, text]), resources);
  const other = runNative(foreman.source, ["agent-foreman-notes", foreman.day]);
  assert.ok(!other.includes("post-resources"));
  const body = html => html.match(/<article>[\s\S]+?<\/article>/)[0].replace(/>\s+</g, "><");
  assert.equal(body(other), body(article.replace(nav[0], "")));
  assert.ok(page.includes('rel="canonical" href="https://blasto.dev/blog/one-seat-left/"'));
  assert.ok(page.includes('<time datetime="2024-02-29">February 29, 2024</time>'));
  assert.ok(page.includes("<h1>" + rows[0].title + "</h1>"));
  assert.deepEqual([...page.matchAll(/<h2>(.*?)<\/h2>/g)].map(m => m[1]), rows.slice(1).map(row => row.title));
  for (const { story, pr } of rows) {
    assert.ok(page.includes("<p>" + story + "</p>"));
    assert.ok(page.includes('href="https://github.com/blasto333/blasto/pull/' + pr + '"'));
  }
  const escaped = render(JSON.stringify(rows.map(row => ({
    ...row, title: "Tea & Cake", story: 'A "café" <script> & tea',
  }))));
  assert.ok(escaped.includes("<h1>Tea &amp; Cake</h1>") && escaped.includes("<h2>Tea &amp; Cake</h2>"));
  assert.ok(escaped.includes('content="A &quot;café&quot; &lt;script&gt; &amp; tea"'));
  assert.ok(escaped.includes("<p>A &quot;café&quot; &lt;script&gt; &amp; tea</p>"));
  assert.doesNotMatch(escaped, /<script|&amp;amp;/);

  const longest = [...rows, ...Array(8).fill({ ...rows[2], pr: 4294967295 })];
  const full = render(JSON.stringify(longest));
  assert.equal(full.match(/<h2>/g).length, 10);
  assert.ok(full.includes('href="https://github.com/blasto333/blasto/pull/4294967295"'));

  function reject(input, args = [slug, day]) {
    for (const run of [runNative, runWasi]) {
      assert.throws(() => run(input, args), error => error.status > 0,
        run.name + " accepted " + JSON.stringify(args) + " with " + input);
    }
  }
  for (const value of [...badSlugs, "../post", 'x" onclick="bad']) reject(source, [value, day]);
  for (const value of badDays) reject(source, [slug, value]);
  for (const input of ["{", "{}", "[]", duplicate, JSON.stringify(rows.slice(1)), JSON.stringify([...longest, rows[1]])]) {
    reject(input);
  }
  for (const change of [
    { title: "" }, { title: 1 }, { story: "  " }, { story: null }, { story: undefined },
    { url: "https://example.com/" }, ...[0, -1, 1.5, 4294967296, "42"].map(pr => ({ pr })),
  ]) {
    reject(JSON.stringify([rows[0], rows[1], { ...rows[2], ...change }]));
  }
}

const cwd = mkdtempSync(join(tmpdir(), "blasto-posts-"));
try {
  checkFiles(cwd);
  checkOutput(cwd);
  checkArticle(cwd);
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
