import { closeSync, constants, fstatSync, openSync, readSync } from "node:fs";

const u32 = 4294967295;
export const id = /^[a-z][a-z0-9_-]{0,47}$/;
export const header = ["version", "operation", "revision"];

export function requireThat(value, message) {
  if (!value) throw new Error(message);
}

export function readJson(path, identity) {
  let fd;
  try {
    fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    const info = fstatSync(fd);
    requireThat(info.isFile() && info.size <= 65536, "size");
    if (identity) identity.file = info.dev + "/" + info.ino;
    const bytes = Buffer.alloc(info.size + 1);
    requireThat(readSync(fd, bytes) === info.size, "size");
    const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(0, info.size));
    // A colon outside a JSON string denotes an object member. A duplicate key
    // (even escaped differently) leaves fewer members after parsing.
    let members = text.replace(/"(?:[^"\\]|\\.)*"/g, "").split(":").length - 1;
    const data = JSON.parse(text, (_, value, context) => {
      if (value && typeof value === "object" && !Array.isArray(value)) members -= Object.keys(value).length;
      if (typeof value === "number") requireThat(/^(0|[1-9]\d*)$/.test(context.source), "integer");
      return value;
    });
    requireThat(members === 0, "keys");
    return data;
  } catch {
    throw new Error("Use a regular UTF-8 JSON file up to 64 KiB with unique keys and unsigned integers.");
  } finally {
    if (fd !== undefined) closeSync(fd);
  }
}

export function record(value) {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

export function exact(value, keys, label) {
  requireThat(record(value) && Object.keys(value).length === keys.length &&
    keys.every(k => Object.hasOwn(value, k)), "Check fields in " + label + ".");
}

export function line(value) {
  return typeof value === "string" && value.trim().length && value.length <= 240 &&
    !/[\p{Cc}\p{Cf}\p{Cs}\u2028\u2029]/u.test(value);
}

export function number(value, { min, max }, label) {
  requireThat(Number.isInteger(value) && value >= min && value <= max,
    label + " needs a whole number from " + min + " to " + max + ".");
}

export function bound(range, version, output = false) {
  const fields = ["min", "max"];
  if (version >= 2) fields.push("unit");
  if (output && version === 3) fields.push("allowMissing");
  exact(range, fields, "range");
  if (version >= 2) {
    requireThat(typeof range.unit === "string" && id.test(range.unit), "Check unit ID.");
  }
  if (output && version === 3) {
    requireThat(typeof range.allowMissing === "boolean", "Set allowMissing to true or false.");
  }
  number(range.min, { min: 0, max: u32 }, "Minimum");
  number(range.max, { min: range.min, max: u32 }, "Maximum");
}

export function checkHeader(spec, versions) {
  requireThat(versions.includes(spec.version) && typeof spec.operation === "string" &&
    /^[a-z][a-z0-9_.-]{0,63}$/.test(spec.operation), "Check spec version and operation ID.");
  number(spec.revision, { min: 1, max: u32 }, "Revision");
}
