// Synthetic fixtures only. No screen, browser, network or recording is needed.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import {
  existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, symlinkSync, truncateSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const cli = fileURLToPath(new URL("../capture.mjs", import.meta.url));
const ffmpeg = "/usr/bin/ffmpeg";
const options = { encoding: "utf8", timeout: 30000, killSignal: "SIGKILL" };
const tmp = mkdtempSync(join(tmpdir(), "blasto-capture-"));
let sequence = 0;
function run(source, ok, flags = ["--no-ocr"], out = join(tmp, "new-" + ++sequence)) {
  const result = spawnSync(process.execPath, [cli, source, out, ...flags], options);
  if (result.error) throw result.error;
  assert.equal(result.status, ok ? 0 : 1, result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /private-name|SAVE CART/);
  if (!ok) {
    assert.equal(existsSync(join(out, "evidence.json")), false);
    return;
  }
  const manifest = join(out, "evidence.json");
  assert.equal(statSync(out).mode & 0o077, 0);
  assert.equal(statSync(manifest).mode & 0o077, 0);
  assert.ok(statSync(manifest).size <= 1024 * 1024);
  const evidence = JSON.parse(readFileSync(manifest, "utf8"));
  assert.equal(evidence.schema, "blasto.evidence.v1");
  assert.equal(evidence.review_required, true);
  assert.doesNotMatch(JSON.stringify(evidence), /private-name/);
  assert.equal(readdirSync(out).length, 1 + evidence.frames.length);
  for (const [i, frame] of evidence.frames.entries()) {
    assert.equal(frame.file, "frame-" + String(i + 1).padStart(2, "0") + ".png");
    const path = join(out, frame.file);
    assert.equal(statSync(path).mode & 0o077, 0);
    const still = readFileSync(path);
    assert.equal(still.subarray(0, 8).toString("hex"), "89504e470d0a1a0a");
    assert.equal(frame.width, still.readUInt32BE(16));
    assert.equal(frame.height, still.readUInt32BE(20));
    assert.ok(frame.width <= 1280 && frame.height <= 720);
    if (flags.includes("--no-ocr")) {
      assert.equal(frame.ocr, "skipped");
      assert.deepEqual(frame.words, []);
    }
  }
  return evidence.frames;
}

function test() {
  // URLs, devices, disguised playlists, mismatched signatures and oversized inputs.
  run("https://private-name.invalid/input.mp4", false);
  run("/dev/zero", false);
  const source = join(tmp, "private-name.mp4");
  writeFileSync(source, "#EXTM3U\n#EXTINF:5,\nfile:///dev/zero\n");
  run(source, false);
  writeFileSync(source, Buffer.from("00000018667479706d703432", "hex"));
  run(source, false);
  truncateSync(source, 32 * 1024 * 1024 + 1);
  run(source, false);
  run(source, false, ["--unsafe"]);

  if (process.platform !== "linux" || !existsSync(ffmpeg) || !existsSync("/usr/bin/prlimit")) {
    console.log("Capture decoder tests skipped. Linux, FFmpeg 7 and prlimit required.");
    return;
  }
  const ff = (...args) => execFileSync(ffmpeg, ["-v", "error", "-nostdin", ...args], options);
  const available = ff("-filters").includes("drawtext") && existsSync("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf");
  const still = join(tmp, "private-name; sample.png");
  ff("-f", "lavfi", "-i", "color=c=white:s=480x160:r=1:d=1",
    ...(available ? ["-vf", "drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf:text='SAVE CART':fontsize=52:fontcolor=black:x=40:y=60"] : []),
    "-frames:v", "1", "-threads", "1", still);
  const frames = run(still, true, []);
  assert.equal(frames.length, 1);
  assert.equal(frames[0].time_ms, 0);
  const { ocr, words } = frames[0];
  assert.ok(["ok", "unavailable"].includes(ocr));
  if (ocr === "ok" && available) {
    assert.ok(words.some(word => word.text === "SAVE"));
    for (const word of words) {
      assert.ok(word.x >= 0 && word.width > 0 && word.x + word.width <= 480);
      assert.ok(word.y >= 0 && word.height > 0 && word.y + word.height <= 160);
    }
  }
  const link = join(tmp, "link.png");
  symlinkSync(still, link);
  run(link, false);
  run(still, false, [], tmp);
  const tooManyPixels = join(tmp, "large.png");
  ff("-f", "lavfi", "-i", "color=s=3200x3200:d=1", "-frames:v", "1", "-threads", "1", tooManyPixels);
  run(tooManyPixels, false);
  const jpeg = join(tmp, "sample.jpg");
  ff("-f", "lavfi", "-i", "color=s=1600x900:d=1", "-frames:v", "1", "-threads", "1", jpeg);
  assert.equal(run(jpeg, true)[0].width, 1280);
  // The WebM has frames every three seconds. The next real frame after 5 s is at 6 s.
  const videos = [
    ["mp4", "mpeg4", "1", 69, Array.from({ length: 12 }, (_, i) => i * 5000)],
    ["webm", "libvpx", "1/3", 11, [0, 6000]],
  ];
  for (const [extension, codec, rate, seconds, expected] of videos) {
    const video = join(tmp, "sample." + extension);
    ff("-f", "lavfi", "-i", "color=s=320x180:r=" + rate + ":d=" + seconds, "-c:v", codec, "-threads", "1", video);
    assert.deepEqual(run(video, true).map(frame => frame.time_ms), expected);
  }
  console.log("Capture passed. PNG, JPEG, MP4, WebM, local OCR (" + ocr + "), frame limits and rejected inputs checked.");
}

try {
  test();
} finally {
  rmSync(tmp, { recursive: true, force: true });
}
