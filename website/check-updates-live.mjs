// Read-only follow-up after the normal website workflow. Run against the deployed revision.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { prepareUpdates } from "./updates.mjs";

const read = name => readFile(new URL(name, import.meta.url));
const [latest] = prepareUpdates((await read("updates.json")).toString("utf8"));
for (const file of ["blasto-vision.pdf", "updates/index.html", "updates/updates.css",
  "updates/feed.xml", "updates/" + latest.day + "/index.html"]) {
  const url = "https://blasto.dev/" + file.replace(/index\.html$/, "");
  const response = await fetch(url, { redirect: "error", signal: AbortSignal.timeout(12000) });
  assert.equal(response.status, 200, url);
  if (file.endsWith(".pdf")) assert.match(response.headers.get("content-type") || "", /^application\/pdf\b/i);
  const bytes = await read("public/" + file);
  assert.ok(bytes.equals(Buffer.from(await response.arrayBuffer())), url + " differs from this build");
  console.log("Verified", url);
}
