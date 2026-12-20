import { validName } from "./infer.mjs";

const outputs = ["total", "result", "output"];
const inRange = (n, high, low = 0) => Number.isInteger(n) && n >= low && n <= high;

// Accept only a simple form with one label and one unsigned number per row.
// A number elsewhere on the screen is never a substitute for a missing value.
export function suggestFrame(frame, inputs) {
  if (!Array.isArray(inputs) || !inRange(inputs.length, 4, 1) || !Array.from(inputs).every(validName)) return null;
  const names = inputs.map(name => name.toLowerCase());
  if (new Set(names).size !== names.length || names.some(name => outputs.includes(name))) return null;
  if (!frame || frame.ocr !== "ok" || typeof frame.file !== "string" ||
      !/^frame-(0[1-9]|1[0-2])\.png$/.test(frame.file) || !inRange(frame.time_ms, 59999) ||
      !inRange(frame.width, 1280, 1) || !inRange(frame.height, 720, 1) ||
      !Array.isArray(frame.words) || frame.words.length !== 2 * (names.length + 1)) return null;

  for (const word of frame.words) {
    if (!word || typeof word.text !== "string" || word.text.length > 33 ||
        !inRange(word.x, frame.width) || !inRange(word.y, frame.height) ||
        !inRange(word.width, frame.width - word.x, 1) || !inRange(word.height, frame.height - word.y, 1)) return null;
  }
  const words = [...frame.words].sort((a, b) => a.y - b.y);
  const values = new Map();
  let bottom = 0;
  for (let i = 0; i < words.length; i += 2) {
    const [label, number] = words.slice(i, i + 2).sort((a, b) => a.x - b.x);
    const gap = number.x - label.x - label.width;
    const height = Math.min(label.height, number.height);
    if (words[i].y < bottom || words[i + 1].y - words[i].y > height / 3 ||
        Math.max(label.height, number.height) > height * 2 || gap <= 0 || gap > height * 3) return null;
    bottom = Math.max(label.y + label.height, number.y + number.height);
    if (!/^[A-Za-z][A-Za-z0-9_]{0,31}:?$/.test(label.text) ||
        !/^(0|[1-9][0-9]{0,9})$/.test(number.text) || Number(number.text) > 4294967295) return null;
    const name = label.text.replace(/:$/, "").toLowerCase();
    const key = outputs.includes(name) ? "total" : name;
    if (values.has(key) || (key !== "total" && !names.includes(key))) return null;
    values.set(key, Number(number.text));
  }
  return { values: names.map(name => values.get(name)), expected: values.get("total") };
}
