import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { suggestFrame } from "../read-frame.mjs";

// Coordinates from the synthetic form below. A reviewer still needs to confirm.
const labels = ["price", "quantity"];
const expected = { values: [5, 3], expected: 15 };
const words = [
  ["Price", 44, 40, 101, 33], ["5", 165, 41, 20, 32],
  ["Quantity", 42, 140, 187, 42], ["3", 247, 140, 21, 33],
  ["Total", 40, 240, 99, 33], ["15", 162, 241, 47, 32],
].map(([text, x, y, width, height]) => ({ text, x, y, width, height }));
const frame = { file: "frame-01.png", time_ms: 0, width: 560, height: 360, ocr: "ok", words };
const edit = (i, patch) => ({ ...frame, words: words.map((word, n) => i === n ? { ...word, ...patch } : word) });
assert.deepEqual(suggestFrame(frame, labels), expected);
assert.deepEqual(suggestFrame({ ...frame, words: [...words].reverse() }, ["quantity", "price"]),
  { values: [3, 5], expected: 15 });
for (const text of ["RESULT", "Output:", "total"]) assert.deepEqual(suggestFrame(edit(4, { text }), labels), expected);
assert.deepEqual(suggestFrame(edit(1, { text: "0" }), labels), { values: [0, 3], expected: 15 });
for (const text of ["5.", "5.00", "1,000", "$5", "-5", "+5", "5e2", "0x5", "05", "4294967296", "5\n", null]) {
  assert.equal(suggestFrame(edit(1, { text }), labels), null);
}
for (const bad of [
  null, {}, { ...frame, time_ms: 60000 }, { ...frame, width: [560] }, { ...frame, ocr: "skipped" },
  { ...frame, file: "../frame-01.png" }, { ...frame, words: words.slice(0, 5) }, { ...frame, words: [...words, words[1]] },
  edit(0, { text: "PRICE." }), edit(0, { text: "Date" }), edit(0, { text: "Quantity" }),
  edit(0, { text: "Result" }), edit(1, { x: 142 }), edit(1, { x: 440 }), edit(1, { y: 100 }),
  edit(1, { y: -1 }), edit(2, { y: 50 }), edit(3, { width: 0 }), edit(5, { height: 200 }),
]) assert.equal(suggestFrame(bad, labels), null);
for (const names of [[], ["price", "PRICE"], ["quantity", "output"], ["price", null], null]) {
  assert.equal(suggestFrame(frame, names), null);
}
console.log("OCR suggestions passed. Only nearby whole numbers in unambiguous rows accepted.");

// On supported Linux hosts check actual glyph recognition with no saved media.
const ff = "/usr/bin/ffmpeg";
const font = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf";
const options = { timeout: 20000, encoding: "utf8", killSignal: "SIGKILL" };
if (process.platform === "linux" && [ff, font, "/usr/bin/prlimit", "/usr/bin/tesseract"].every(existsSync) &&
    execFileSync(ff, ["-v", "error", "-filters"], options).includes("drawtext") &&
    execFileSync(ff, ["-v", "error", "-protocols"], options).includes("  fd\n") &&
    execFileSync("/usr/bin/tesseract", ["--list-langs"], options).split("\n").includes("eng")) {
  const tmp = mkdtempSync(join(tmpdir(), "blasto-read-frame-"));
  try {
    const image = join(tmp, "sample.png");
    const capture = fileURLToPath(new URL("../capture.mjs", import.meta.url));
    const draw = ["Price 5", "Quantity 3", "Total 15"].map((text, i) =>
      "drawtext=fontfile=" + font + ":text='" + text + "':fontsize=44:fontcolor=black:x=40:y=" + (40 + i * 100));
    execFileSync(ff, ["-v", "error", "-nostdin", "-f", "lavfi", "-i", "color=white:s=560x360:d=1",
      "-vf", draw.join(","), "-frames:v", "1", "-threads", "1", image], options);
    execFileSync(process.execPath, [capture, image, join(tmp, "out")], options);
    const result = JSON.parse(readFileSync(join(tmp, "out", "evidence.json"), "utf8"));
    assert.deepEqual(suggestFrame(result.frames[0], labels), expected);
    console.log("Synthetic PNG, English OCR and numeric suggestions passed.");
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}
