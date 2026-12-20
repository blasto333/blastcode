// Optional Linux integration test with known answers in a synthetic screen recording.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const cli = resolve(process.argv[2] ?? "target/release/blasto");
const here = name => fileURLToPath(new URL("../" + name, import.meta.url));
const dir = mkdtempSync(join(tmpdir(), "blasto-recording-"));
function run(program, args, input) {
  return execFileSync(program, args, { input, cwd: dir, encoding: "utf8", timeout: 180000 });
}
try {
  const font = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf";
  const rows = [["Price 5", "Quantity 3", "Total 15"], ["Price 2", "Quantity 4", "Total 8"]];
  const filters = rows.flatMap((page, i) => page.map((text, line) =>
    "drawtext=fontfile=" + font + ":text='" + text + "':fontsize=44:fontcolor=black:x=40:y=" +
    (40 + 100 * line) + ":enable='" + (i ? "gte" : "lt") + "(t,5)'"));
  run("/usr/bin/ffmpeg", ["-v", "error", "-nostdin", "-f", "lavfi", "-i",
    "color=c=white:s=560x360:r=1:d=11", "-vf", filters.join(","), "-threads", "1",
    "-c:v", "mpeg4", "-q:v", "2", "tickets.mp4"]);
  run(process.execPath, [here("capture.mjs"), "tickets.mp4", "media"]);
  // Accept the two known screens, decline the repeated frame and finish.
  run(process.execPath, [here("observe.mjs"), "seen", "--evidence", "media/evidence.json"],
    "\n\ny\ny\nn\nn\n\n");
  const data = JSON.parse(readFileSync(join(dir, "seen/observations.json"), "utf8"));
  assert.deepEqual(data.cases.map(row => [...row.values, row.expected]), [[5, 3, 15], [2, 4, 8]]);
  run(process.execPath, [here("convert.mjs"), "draft", "--cli", cli, "--observed", "seen/observations.json", "--verify"]);
  assert.equal(run(join(dir, "draft/preview/app"), ["7", "4"]), "28\n");
  console.log("Video to Blasto passed. Two confirmed frames, one skipped, a new calculation checked.");
} finally {
  rmSync(dir, { recursive: true, force: true });
}
