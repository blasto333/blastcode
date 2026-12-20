// Optional local evidence. A name is never permission to use a resource.
import { closeSync, constants, fstatSync, lstatSync, openSync, readSync } from "node:fs";
import { join, parse, resolve, sep } from "node:path";

const MAX_BYTES = 1024 * 1024;
const valid = ok => { if (!ok) throw new Error("Unknown inventory"); };

// Only read named snapshots. Pin each directory on Linux so even a renamed
// parent cannot redirect the next open to a user-controlled link.
function read(dir, file) {
  valid(typeof dir === "string" && dir.length > 0 && constants.O_NOFOLLOW && constants.O_DIRECTORY);
  const path = resolve(dir);
  const root = parse(path).root;
  let base = root;
  const flags = constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;
  const handles = [];
  try {
    const parts = path.slice(root.length).split(sep).filter(Boolean);
    valid(parts.length <= 128);
    for (const part of parts) {
      const child = join(base, part);
      valid(lstatSync(child).isDirectory());
      const fd = openSync(child, flags | constants.O_DIRECTORY);
      handles.push(fd);
      base = process.platform === "linux" ? "/proc/self/fd/" + fd : child;
    }
    const entry = join(base, file);
    const before = lstatSync(entry);
    valid(before.isFile() && before.nlink === 1 && before.size <= MAX_BYTES);
    const fd = openSync(entry, flags);
    handles.push(fd);
    const current = fstatSync(fd);
    valid(current.isFile() && current.nlink === 1 && current.ino === before.ino && current.dev === before.dev &&
      current.size === before.size);
    const bytes = Buffer.alloc(current.size + 1);
    valid(readSync(fd, bytes) === current.size);
    const text = new TextDecoder("utf8", { fatal: true }).decode(bytes.subarray(0, current.size));
    // JSON.parse collapses duplicate keys, including duplicate pagination flags.
    let fields = text.replace(/"(?:[^"\\]|\\.)*"/g, "").split(":").length - 1;
    const data = JSON.parse(text, (_, value) => {
      if (value && typeof value === "object" && !Array.isArray(value)) fields -= Object.keys(value).length;
      return value;
    });
    valid(fields === 0);
    return data;
  } finally {
    for (const fd of handles.reverse()) closeSync(fd);
  }
}

function queueName(url) {
  valid(typeof url === "string");
  // Never include an account number, URL, query string or ARN in the report.
  return /^https:\/\/sqs\.[a-z0-9-]+\.amazonaws\.com(?:\.cn)?\/\d{12}\/([\w.-]+)$/.exec(url)?.[1];
}

const specs = {
  cloudflare: [
    ["workers", "http", "Worker", null, row => row.name ?? row.script_name],
    ["d1", "database", "D1", null, row => row.name],
    ["buckets", "objects", "R2", "buckets", row => row.name],
    ["queues", "queue", "Queues", null, row => row.queue_name],
    ["schedules", "schedule", "Cron Trigger", "schedules", row => row.cron],
  ],
  aws: [
    ["functions", "http", "Lambda", "Functions", row => row.FunctionName],
    ["tables", "database", "DynamoDB", "TableNames", name => name],
    ["buckets", "objects", "S3", "Buckets", row => row.Name],
    ["queues", "queue", "SQS", "QueueUrls", queueName],
    ["schedules", "schedule", "EventBridge Scheduler", "Schedules", row => row.Name],
  ],
};

function names(data, provider, [file, need, kind, key, extract]) {
  const cf = provider === "cloudflare";
  const wrapped = cf && Object.hasOwn(data, "result");
  if (wrapped) valid(data.success === true &&
    (data.errors === undefined || (Array.isArray(data.errors) && !data.errors.length)));
  else valid(!Object.hasOwn(data, "success"));
  const body = wrapped ? data.result : data;
  const rows = cf && Array.isArray(body) ? body : key && body[key];
  valid(Array.isArray(rows) && rows.length <= 4096);
  for (const info of [data, body, data.result_info, data.result_info?.cursors, body.result_info, body.result_info?.cursors]) {
    if (info == null) continue;
    valid(typeof info === "object");
    for (const flag of ["NextToken", "NextMarker", "LastEvaluatedTableName", "ContinuationToken",
      "NextContinuationToken", "IsTruncated", "truncated", "cursor", "after", "before", "has_more", "next_cursor"]) {
      valid(!info[flag]);
    }
    valid((info.page === undefined || info.page === 1) &&
      (info.count === undefined || info.count === rows.length) &&
      (info.total_pages === undefined || info.total_pages === 1 || (!rows.length && info.total_pages === 0)) &&
      (info.total_count === undefined || info.total_count === rows.length));
  }
  return rows.map(row => {
    const name = extract(row);
    valid(typeof name === "string");
    if (cf && file === "schedules") {
      valid(/^(?:[0-5]?\d) (?:[01]?\d|2[0-3]) \* \* \*$/.test(name));
    } else {
      valid(/^[A-Za-z0-9_][A-Za-z0-9_.-]{0,127}$/.test(name) &&
        !/^(?:[0-9a-f]{32}|[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}|(?:AKIA|ASIA)[A-Z0-9]{16})$/i.test(name) &&
        !/^(?:gh[pousr]_|github_pat_|sk[-_]|cf[a-z]+_)/i.test(name) &&
        !/\d{12}/.test(name));
    }
    return { need, kind, name };
  });
}

export function inventory(dir, provider) {
  if (provider !== "cloudflare" && provider !== "aws") throw new Error("Choose cloudflare or aws.");
  const found = [];
  const warnings = [];
  for (const spec of specs[provider]) {
    const file = spec[0] + ".json";
    try {
      const list = names(read(dir, file), provider, spec);
      found.push(...list);
    } catch {
      warnings.push(file + " unknown. Supply one complete, readable list with safe names.");
    }
  }
  return { found, warnings };
}
