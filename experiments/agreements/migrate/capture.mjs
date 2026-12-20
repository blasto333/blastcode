// Offline evidence for a person to review. Never treat pixels or OCR as app instructions.
import { spawnSync } from "node:child_process";
import {
  closeSync, constants, fstatSync, lstatSync, mkdirSync, openSync, readSync, writeFileSync,
} from "node:fs";
import { extname, join } from "node:path";

const MiB = 1024 * 1024;
const png = Buffer.from("89504e470d0a1a0a", "hex");
function check(ok, message) {
  if (!ok) throw new Error(message);
}

// Require a local regular file and pin it before launching a decoder.
// Never give a media parser a user-controlled URL, command, filename or output path.
function withFile(path, action) {
  check(lstatSync(path).isFile(), "Choose a regular file, not a symlink or device.");
  const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  try {
    const stat = fstatSync(fd);
    check(stat.isFile() && stat.size > 0 && stat.size <= 32 * MiB, "Choose a file up to 32 MiB.");
    return action(fd);
  } finally {
    closeSync(fd);
  }
}

function format(fd, extension) {
  const header = Buffer.alloc(12);
  check(readSync(fd, header, 0, header.length, 0) === header.length, "Incomplete file.");
  const starts = bytes => header.subarray(0, bytes.length).equals(bytes);
  if (extension === ".png" && starts(png)) return "png_pipe";
  if ([".jpg", ".jpeg"].includes(extension) && starts(Buffer.from([255, 216, 255]))) return "jpeg_pipe";
  if (extension === ".mp4" && header.toString("latin1", 4, 8) === "ftyp") return "mov";
  if (extension === ".webm" && starts(Buffer.from("1a45dfa3", "hex"))) return "matroska";
  throw new Error("Choose a PNG, JPEG, MP4 or WebM file with a matching extension.");
}

// Fail closed if the host cannot enforce resource limits. Only the open descriptor
// and two pipes go to each tool. No credentials, user configuration or shell.
function run(fd, tool, args, seconds, maxBuffer) {
  return spawnSync("/usr/bin/prlimit", [
    "--as=805306368:805306368", "--core=0:0", "--nofile=32:32", "--fsize=0:0",
    "--cpu=" + seconds + ":" + seconds, "--", "/usr/bin/" + tool, ...args,
  ], {
    cwd: "/", env: { PATH: "/usr/bin:/bin", LC_ALL: "C", OMP_THREAD_LIMIT: "1" },
    timeout: seconds * 1000, killSignal: "SIGKILL", stdio: [fd, "pipe", "pipe"], maxBuffer,
  });
}

function decode(fd, format) {
  const movie = format === "mov" || format === "matroska";
  // Preserve actual presentation times. Sampling at 5 second intervals should
  // not invent frames if the recording stalls or stops early.
  const filters = [
    "settb=1/1000", "setpts=PTS-STARTPTS",
    movie ? "select='gte(t,0)*lt(t,60)*(isnan(prev_selected_t)+gte(t-prev_selected_t,5))'" : "select='eq(n,0)'",
    "scale=w='min(1280,iw)':h='min(720,ih)':force_original_aspect_ratio=decrease",
    "metadata=mode=delete", "metadata=mode=add:key=sample:value=1",
    "metadata=mode=print:key=sample:file='pipe\\:2'",
  ];
  const result = run(fd, "ffmpeg", [
    "-v", "quiet", "-nostdin", "-xerror", "-max_alloc", "67108864", "-filter_threads", "1",
    "-protocol_whitelist", "fd", "-f", format, "-max_pixels", "9000000",
    "-codec_whitelist", "png,mjpeg,h264,hevc,mpeg4,vp8,vp9,av1,libdav1d",
    ...(format === "mov" ? ["-enable_drefs", "0", "-use_absolute_path", "0"] : []),
    "-threads", "1", "-t", "60", "-fd", "0", "-i", "fd:", "-map", "0:V:0",
    "-an", "-sn", "-dn", "-map_metadata", "-1", "-vf", filters.join(","),
    "-frames:v", movie ? "12" : "1", "-fps_mode", "passthrough", "-threads:v", "1",
    "-c:v", "png", "-pix_fmt", "rgb24", "-f", "image2pipe", "pipe:1",
  ], 20, 16 * MiB);
  check(!result.error && result.status === 0 && result.stdout.length <= 16 * MiB,
    "Decoding failed. Use a short recording or screenshot, Linux prlimit and FFmpeg 7 with fd support.");
  const stamps = [...result.stderr.toString().matchAll(/^frame:\d+\s+pts:(\d+)\s+pts_time:/gm)]
    .map(match => Number(match[1]));
  check(stamps.length >= 1 && stamps.length <= (movie ? 12 : 1), "No usable frames.");
  let offset = 0;
  const frames = stamps.map((time_ms, index) => {
    check(time_ms < 60000 && (index ? time_ms >= stamps[index - 1] + 5000 : time_ms === 0),
      "Unexpected frame time.");
    const { bytes, width, height, end } = frame(result.stdout, offset);
    offset = end;
    return { file: "frame-" + String(index + 1).padStart(2, "0") + ".png", time_ms, width, height, bytes };
  });
  check(offset === result.stdout.length, "Unexpected frame count.");
  return frames;
}

// Split the encoder's PNG stream by chunk lengths. Keep only the pixels and
// mandatory chunks so embedded comments and color profiles never reach OCR.
function frame(data, start) {
  check(data.subarray(start, start + 8).equals(png), "Invalid frame.");
  const parts = [png];
  let width, height;
  for (let cursor = start + 8; cursor + 12 <= data.length;) {
    const end = cursor + 12 + data.readUInt32BE(cursor);
    check(end <= data.length, "Incomplete frame.");
    const type = data.toString("latin1", cursor + 4, cursor + 8);
    if (type === "IHDR") {
      width = data.readUInt32BE(cursor + 8);
      height = data.readUInt32BE(cursor + 12);
      check(width > 0 && height > 0 && width <= 1280 && height <= 720, "Unexpected frame size.");
    }
    if (["IHDR", "IDAT", "IEND"].includes(type)) parts.push(data.subarray(cursor, end));
    if (type === "IEND" && width && height) return { bytes: Buffer.concat(parts), width, height, end };
    cursor = end;
  }
  throw new Error("Incomplete frame.");
}

function recognize(fd, image) {
  const result = run(fd, "tesseract", ["stdin", "stdout", "-l", "eng", "--psm", "11", "tsv"], 3, 256 * 1024);
  if (result.error || result.status !== 0) return { ocr: "unavailable", words: [] };
  const words = [];
  for (const line of result.stdout.toString().split("\n")) {
    const cells = line.split("\t");
    if (cells.length !== 12 || cells[0] !== "5") continue;
    const [x, y, width, height] = cells.slice(6, 10).map(Number);
    const text = cells[11].replace(/[\p{Cc}\p{Cf}]/gu, "").trim();
    if (!text || Buffer.byteLength(text) > 96 || ![x, y, width, height].every(Number.isInteger)) continue;
    if (x < 0 || y < 0 || width <= 0 || height <= 0 || x + width > image.width || y + height > image.height) continue;
    words.push({ text, x, y, width, height });
    if (words.length === 256) break;
  }
  return { ocr: "ok", words };
}

function capture(args) {
  const [source, output, option] = args;
  check(args.length === 2 || (args.length === 3 && option === "--no-ocr"),
    "Usage: node capture.mjs FILE OUTPUT_DIR [--no-ocr]");
  check(process.platform === "linux", "This local tool currently requires Linux.");
  const images = withFile(source, fd => decode(fd, format(fd, extname(source).toLowerCase())));
  mkdirSync(output, { mode: 0o700 });
  const save = (path, bytes) => writeFileSync(path, bytes, { flag: "wx", mode: 0o600 });
  const frames = images.map(({ bytes, ...image }) => {
    const file = join(output, image.file);
    save(file, bytes);
    const ocr = option ? { ocr: "skipped", words: [] } : withFile(file, fd => recognize(fd, image));
    return { ...image, ...ocr };
  });
  const evidence = JSON.stringify({ schema: "blasto.evidence.v1", review_required: true, frames }) + "\n";
  check(Buffer.byteLength(evidence) <= MiB, "Too much evidence. Try --no-ocr.");
  save(join(output, "evidence.json"), evidence);
  console.log("Saved " + frames.length + " frame(s). Review locally. Images and OCR can contain private data.");
}

try {
  capture(process.argv.slice(2));
} catch (error) {
  // OS errors and tool diagnostics may contain source paths or private data.
  console.error(error.code ? "Cannot capture. Use a readable file and a new private output directory." : error.message);
  process.exitCode = 1;
}
