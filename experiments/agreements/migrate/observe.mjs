// Guided transcription only. No connection to the app, model or browser.
import {
  closeSync, constants, fstatSync, lstatSync, mkdirSync, openSync, readSync, writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { validName } from "./infer.mjs";
import { suggestFrame } from "./read-frame.mjs";

function requireThat(ok, message) {
  if (!ok) throw new Error(message);
}

// Read a bounded local snapshot. Never follow file names from a manifest or
// take a number from OCR without a person confirming it against the picture.
function loadFrames(path) {
  const max = 1024 * 1024;
  const invalid = "Choose a local evidence.json file up to 1 MiB with 1 to 12 frames.";
  let data;
  try {
    requireThat(lstatSync(path).isFile(), invalid);
    const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    try {
      const stat = fstatSync(fd);
      requireThat(stat.isFile() && stat.size <= max, invalid);
      const bytes = Buffer.alloc(stat.size);
      requireThat(readSync(fd, bytes, 0, bytes.length, 0) === bytes.length, invalid);
      data = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));
    } finally {
      closeSync(fd);
    }
  } catch {
    throw new Error(invalid);
  }
  const frames = data?.frames;
  requireThat(Array.isArray(frames) && frames.length >= 1 && frames.length <= 12, invalid);
  return frames.map(frame => {
    requireThat(frame && typeof frame === "object" && !Array.isArray(frame), invalid);
    const time = frame.time_ms;
    requireThat(time === undefined || (Number.isInteger(time) && time >= 0 && time < 60000), invalid);
    return frame;
  });
}

function identifier(name) {
  requireThat(validName(name), "Choose a short Blasto name like price.");
  return name;
}

function number(text) {
  requireThat(/^(0|[1-9][0-9]{0,9})$/.test(text) && Number(text) <= 4294967295,
    "Enter a whole number from 0 through 4294967295.");
  return Number(text);
}

// Using one iterator also preserves pasted lines and piped answers.
async function* answers() {
  process.stdin.setEncoding("utf8");
  let pending = "";
  let size = 0;
  for await (const chunk of process.stdin) {
    size += Buffer.byteLength(chunk);
    requireThat(size <= 16384, "Keep this observation session below 16 KiB.");
    const parts = (pending + chunk).split("\n");
    pending = parts.pop();
    for (const part of parts) yield part.trim();
  }
  if (pending.length) yield pending.trim();
}

async function collect(frames) {
  const lines = answers();
  async function ask(prompt) {
    process.stderr.write(prompt + " ");
    const line = await lines.next();
    requireThat(!line.done, "Input ended before review. Nothing was saved.");
    return line.value;
  }

  console.error("Use an app you may inspect and synthetic data. Never enter credentials or customer details.");
  if (frames) {
    frames.forEach(({ time_ms: time }, i) => console.error("Frame " + (i + 1) + (time === undefined ? "" : " at " + time + " ms")));
    console.error("Check each number yourself. Only confirmed numbers and a screen or frame label will be saved.");
  }
  const name = identifier(await ask("Function name [total]") || "total");
  const names = await ask("Input names, separated by commas [price,quantity]") || "price,quantity";
  const inputs = names.split(",").map(item => identifier(item.trim()));
  requireThat(inputs.length <= 4 && new Set([name, ...inputs]).size === inputs.length + 1,
    "Use 1 to 4 distinct inputs and a different function name.");

  const cases = [];
  for (const [index, frame] of (frames ?? []).entries()) {
    const row = suggestFrame(frame, inputs);
    if (!row) continue;
    const summary = inputs.map((key, i) => key + "=" + row.values[i]).join(", ");
    const label = "Frame " + (index + 1);
    const accepted = await ask(label + " suggests " + summary + " → " + row.expected +
      ". Did you check every number on screen? [y/N]");
    requireThat(/^(y(es)?|no?)?$/i.test(accepted), "Answer yes or no.");
    if (/^y/i.test(accepted)) cases.push({ ...row, evidence: label });
  }
  let manual = true;
  if (cases.length) {
    const answer = await ask("Add a case by hand? [y/N]");
    requireThat(/^(y(es)?|no?)?$/i.test(answer), "Answer yes or no.");
    manual = /^y/i.test(answer);
  }
  while (manual && cases.length < 32) {
    const row = await ask("Observed inputs for " + inputs.join(", ") + " in order, separated by commas?");
    const values = row.split(",").map(item => number(item.trim()));
    requireThat(values.length === inputs.length, "Enter one number for each input.");
    const expected = number(await ask("What whole number did the app show?"));
    let evidence = await ask("Short screen label, for example Cart screen?");
    requireThat(/^[\p{L}\p{N}][\p{L}\p{M}\p{N} ._-]{0,63}$/u.test(evidence),
      "Use a plain screen label of up to 64 characters.");
    if (frames) {
      const frame = number(await ask("Which frame shows this result?"));
      requireThat(frame >= 1 && frame <= frames.length, "Choose a listed frame number.");
      evidence += " (frame " + frame + ")";
    }
    cases.push({ values, expected, evidence });
    if (cases.length === 32) break;
    const more = await ask("Record another case? [y/N]");
    requireThat(/^(y(es)?|no?)?$/i.test(more), "Answer yes or no.");
    if (!/^y/i.test(more)) break;
  }
  const questions = [];
  if (cases.some(a => cases.some(b => a.values.join() === b.values.join() && a.expected !== b.expected))) {
    console.error("Different results for identical inputs. Review missing context before generating code.");
  }
  while (questions.length < 8) {
    const question = await ask("What still needs a decision? Enter a blank line to finish.");
    if (!question) break;
    requireThat(question.length <= 160 && !/[\p{Cc}\p{Cf}\u2028\u2029<>]/u.test(question),
      "Use a plain question of up to 160 characters.");
    questions.push(question);
  }
  return { name, inputs, cases, questions };
}

async function main([output, flag, file, ...extra]) {
  requireThat(output && !output.startsWith("-") && !extra.length &&
    (flag === undefined || (flag === "--evidence" && file)),
    "Usage: node observe.mjs OUTPUT_DIR [--evidence path/to/evidence.json]");
  const review = await collect(file ? loadFrames(file) : undefined);
  try {
    mkdirSync(output, { recursive: true, mode: 0o700 });
    requireThat(lstatSync(output).isDirectory(), "Choose a directory.");
    writeFileSync(join(output, "observations.json"), JSON.stringify(review, null, 2) + "\n",
      { mode: 0o600, flag: "wx" });
  } catch {
    throw new Error("Choose a writable local directory without an existing observations.json.");
  }
  console.log("Saved observations.json for review. Recorded", review.cases.length, "case(s).");
}

try {
  await main(process.argv.slice(2));
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
} finally {
  process.stdin.destroy();
}
