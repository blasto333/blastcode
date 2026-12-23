// Offline example for node ai/job_148.mjs. Each synthetic run is a count
// from 1 to 9 followed by one uppercase ASCII letter. An empty string has no runs.
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";

function decode(input) {
  let text = "";
  for (let i = 0; i < input.length; i += 2) {
    const run = input.slice(i, i + 2);
    if (!/^[1-9][A-Z]$/.test(run)) return { ok: false };
    text += run[1].repeat(Number(run[0]));
  }
  return { ok: true, text };
}

function ownerSummary(result) {
  if (!result.ok) return { status: "failed" };
  return { status: "decoded", length: result.text.length };
}

function describe(summary) {
  if (summary.status === "failed") return "Decoding failed. Each run needs a count followed by a letter.";
  return `Decoded length is ${summary.length} ${summary.length === 1 ? "character" : "characters"}.`;
}

// Check saved replies only after decoding. Accepting the complete prefix
// of the truncated input would give the same answer as the single run.
const examples = [
  {
    "label": "Incomplete final run", "input": "4A2",
    "useful": { "status": "failed" },
    "mistaken": [
      { "status": "decoded", "length": 0 },
      { "status": "decoded", "length": 4 },
      { "status": "failed", "length": 0 },
      { "status": "failed", "length": 4 }
    ]
  },
  {
    "label": "Empty input", "input": "",
    "useful": { "status": "decoded", "length": 0 },
    "mistaken": [{ "status": "failed" }]
  },
  {
    "label": "Single run", "input": "4A",
    "useful": { "status": "decoded", "length": 4 },
    "mistaken": [{ "status": "decoded", "length": 1 }, { "status": "decoded", "length": 2 }]
  }
];

const lines = examples.map(({ label, input, useful, mistaken }) => {
  const summary = ownerSummary(decode(input));
  assert.deepEqual(summary, useful);
  for (const reply of mistaken) assert.ok(!isDeepStrictEqual(summary, reply));

  const message = describe(summary);
  if (summary.status === "failed") {
    assert.ok(!Object.hasOwn(summary, "length"));
    assert.doesNotMatch(message, /length|characters?|\d/i);
  }
  return `${label} · ${message}`;
});
console.log(lines.join("\n"));
