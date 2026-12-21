import { readFileSync, readdirSync, lstatSync } from "node:fs";
import { join } from "node:path";

// Only reviewed, dated files can become output directories. The Blasto
// compiler checks the original document before we read its summary.
export function readPosts(directory) {
  const seen = new Set(["the-last-table"]);
  const posts = [];
  if (!lstatSync(directory).isDirectory()) throw new Error("Expected a blog directory");
  for (const file of readdirSync(directory).sort().reverse()) {
    if (!file.endsWith(".json")) continue;
    const match = /^(\d{4}-\d{2}-\d{2})-([a-z0-9]+(?:-[a-z0-9]+)*)\.json$/.exec(file);
    if (!match) throw new Error("Expected YYYY-MM-DD-post-name.json in " + directory);
    const [, day, slug] = match;
    const date = new Date(day + "T00:00:00Z");
    if (day.startsWith("0000") || !Number.isFinite(date.getTime()) || date.toISOString().slice(0, 10) !== day) {
      throw new Error("Invalid publication date in " + file);
    }
    if (slug.length > 70 || seen.has(slug)) throw new Error("Invalid or repeated blog address in " + file);
    seen.add(slug);
    const path = join(directory, file);
    const stats = lstatSync(path);
    if (!stats.isFile() || stats.size > 32768) throw new Error("Expected a regular file up to 32 KiB at " + path);
    const source = new TextDecoder("utf-8", { fatal: true }).decode(readFileSync(path)).replaceAll("\r\n", "\n");
    posts.push({ day, slug, source });
  }
  return posts;
}

export function summaries(feature, posts) {
  const [cover] = JSON.parse(feature);
  const featured = { day: "2026-12-20", slug: "the-last-table", title: cover.title, story: cover.story,
    series: cover.when, caption: cover.tech };
  return [featured, ...posts.map(({ day, slug, source }) => {
    const [{ title, story }] = JSON.parse(source);
    return { day, slug, title, story, series: "", caption: "" };
  })];
}

// Refuse stale pages and links in a reused build directory. Only the reviewed
// article directories and generated index files belong in this part of the site.
export function checkBlogOutput(directory, posts) {
  const expected = new Set(["the-last-table", ...posts.map(post => post.slug)]);
  const root = lstatSync(directory, { throwIfNoEntry: false });
  if (!root) return;
  if (!root.isDirectory()) throw new Error("Expected a blog output directory");
  const checkIndex = path => {
    const file = lstatSync(path);
    if (!file.isFile() || file.nlink !== 1) throw new Error("Unsafe blog output at " + path);
  };
  for (const name of readdirSync(directory)) {
    const path = join(directory, name);
    if (name === "index.html") {
      checkIndex(path);
      continue;
    }
    if (!expected.has(name) || !lstatSync(path).isDirectory()) {
      throw new Error("Unexpected blog output at " + path + ". Check the directory or use a clean build.");
    }
    for (const child of readdirSync(path)) {
      if (child !== "index.html") throw new Error("Unexpected blog file in " + path);
      checkIndex(join(path, child));
    }
  }
}
