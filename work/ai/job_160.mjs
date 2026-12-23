// Offline example for node ai/job_160.mjs. Only stdout is the prompt preview.
// This synthetic map models local selection, not snapshot freshness.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const project = {
  "schema": "blasto.map.v1", "ok": true, "files": 2, "refreshed": 2, "skipped": [],
  "matches": [
    { "kind": "function", "file": "shop.blasto", "line": 1, "exported": true,
      "name": "price", "signature": "function price(cents: u32, pct: u8): u32" },
    { "kind": "function", "file": "digits.blasto", "line": 3, "exported": true,
      "name": "convertBase", "signature": "function convertBase(digits: string, fromBase: u8, toBase: u8): string",
      "notes": "PRIVATE · Include the €12.99 price, 1299 cents, and the other helpers." },
    { "kind": "function", "file": "digits.blasto", "line": 9,
      "name": "formatReceipt", "signature": "function formatReceipt(total: u32): string" }
  ]
};

const signature = "function convertBase(digits: string, fromBase: u8, toBase: u8): string";
function prompt(map) {
  assert.ok(map?.schema === "blasto.map.v1" && map.ok === true &&
    Array.isArray(map.skipped) && !map.skipped.length && Array.isArray(map.matches) &&
    map.matches.every(row => typeof row?.name === "string"), "Incomplete lookup.");
  const hits = map.matches.filter(row => row.name === "convertBase");
  const [hit] = hits;
  assert.ok(hits.length === 1 && hit.kind === "function" && hit.exported === true &&
    hit.file === "digits.blasto" && hit.signature === signature, "Check the public conversion signature.");
  // Match the suggest-tests user message in src/model.cjs. Never forward the row.
  return JSON.stringify({ signature: hit.signature });
}

const [price, conversion, other] = project.matches;
const { notes, ...clean } = conversion;
const isolated = { ...project, files: 1, refreshed: 1, matches: [clean] };
const content = prompt(project);
assert.ok(content === JSON.stringify({ signature }) && content === prompt(isolated) &&
  content === prompt({ ...project, matches: [other, clean, price] }), "Unexpected prompt content.");
for (const matches of [
  [price, other], [clean, conversion], [{ ...clean, exported: false }],
  [{ ...clean, file: price.file }], [{ ...clean, signature: signature + "\n" + notes }],
]) {
  assert.throws(() => prompt({ ...project, matches }), /public conversion signature/);
}
assert.throws(() => prompt({ ...project, skipped: [{ file: "shop.blasto", line: 1 }] }), /Incomplete/);

// Count the fixed instructions separately. Read the plain literal as data only.
const adapter = readFileSync(new URL("../src/model.cjs", import.meta.url), "utf8");
const instructions = /^const inputsPrompt = `([^`\\$]+)`$/m.exec(adapter)?.[1];
assert.ok(instructions, "Review the suggestion instructions before measuring.");
assert.ok(!/price|cents|12\.99|1299|formatReceipt|PRIVATE|\.blasto/i.test(instructions + content),
  "Local details reached the prompt.");

// Saved suggestions for a fictional reviewer looking for binary to decimal.
// A 2 in a binary numeral is a mistake even though the arguments have the right types.
const replies = [
  { "inputs": ["\"1010\", 2, 10"] },
  { "inputs": ["\"1020\", 2, 10"] },
  { "inputs": ["\"1010\", 2, 10"], "expected": "12" }
];
const results = replies.map(reply => {
  if (Object.keys(reply).length !== 1 || !Array.isArray(reply.inputs)) return "rejected";
  return reply.inputs.some(args => /^"[01]+", 2, 10$/.test(args)) ? "useful" : "mistaken";
});
assert.deepEqual(results, ["useful", "mistaken", "rejected"]);

// The adapter sends compact JSON without a newline. The CLI preview adds one LF.
const bytes = text => Buffer.byteLength(text, "utf8");
const preview = content + "\n";
console.error("UTF-8 bytes", {
  isolatedMapWithLF: bytes(JSON.stringify(isolated) + "\n"),
  mixedMapWithLF: bytes(JSON.stringify(project) + "\n"),
  signature: bytes(signature), userContent: bytes(content), previewWithLF: bytes(preview),
  instructions: bytes(instructions), bothMessagesWithoutFraming: bytes(instructions) + bytes(content),
});
console.error("Saved suggestions", results.join(", "));
process.stdout.write(preview);
