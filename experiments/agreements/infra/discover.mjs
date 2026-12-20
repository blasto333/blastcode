// Read a trusted, stationary local checkout. Never load a module, execute a
// configuration file, or pass any source text into the provider templates.
import {
  closeSync, constants, fstatSync, lstatSync, openSync, opendirSync, readSync, realpathSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";

const skip = /^(?:node_modules|vendor|dist|build|target|out|coverage|generated|cache|fixtures|tests?|__tests__|__pycache__)$/i;
const sensitive = /(?:^|[._-])(?:env|credentials?|secrets?|private[-_]?key|passwords?|tokens?)(?:[._-]|$)/i;
const knownTypes = new Map([
  ["AWS::Serverless::HttpApi", "http"], ["AWS::Serverless::Api", "http"],
  ["AWS::ApiGatewayV2::Api", "http"], ["AWS::ApiGateway::RestApi", "http"],
  ["AWS::DynamoDB::Table", "database"], ["AWS::Serverless::SimpleTable", "database"],
  ["AWS::RDS::DBInstance", "database"], ["AWS::RDS::DBCluster", "database"],
  ["AWS::S3::Bucket", "objects"], ["AWS::SQS::Queue", "queue"],
  ["AWS::Scheduler::Schedule", "schedule"], ["AWS::SecretsManager::Secret", "secret"],
]);

// Keep line numbers. Hide strings in source scans and preserve them in JSONC.
function clean(text, json) {
  const chars = text.split("");
  for (let i = 0; i < chars.length;) {
    const start = i;
    const ch = text[i++];
    if (ch === '"' || (!json && (ch === "'" || ch === "`"))) {
      while (i < chars.length && text[i] !== ch) i += text[i] === "\\" ? 2 : 1;
      i++;
      if (json) continue;
    } else if (ch === "/" && text[i] === "/") {
      while (i < chars.length && !/[\r\n]/.test(text[i])) i++;
    } else if (ch === "/" && text[i] === "*") {
      i = text.indexOf("*/", i + 1);
      if (i < 0) throw Error("Unclosed comment");
      i += 2;
    } else continue;
    for (let j = start; j < i && j < chars.length; j++) {
      if (chars[j] !== "\n") chars[j] = " ";
    }
  }
  if (json) {
    // With comments blanked, an unquoted trailing comma can only precede
    // a closing brace or bracket. Skip through the quoted values again.
    let quoted = false, last = -1;
    for (let i = 0; i < chars.length; i++) {
      if (quoted && chars[i] === "\\") { i++; continue; }
      if (chars[i] === '"') quoted = !quoted;
      if (quoted || /\s/.test(chars[i])) continue;
      if ((chars[i] === "}" || chars[i] === "]") && chars[last] === ",") chars[last] = " ";
      last = i;
    }
  }
  return chars.join("");
}

function config(name, text, add, warn) {
  const data = JSON.parse(name === "wrangler.jsonc" ? clean(text, true) : text);
  if (name.startsWith("wrangler.")) {
    if (data.env) warn("Check named Wrangler environments separately. Only top-level bindings were scanned.");
    if (data.route || data.routes?.length || data.workers_dev === true || data.assets?.directory) add("http", "Wrangler route or assets");
    for (const [need, rows] of [
      ["database", data.d1_databases], ["objects", data.r2_buckets], ["schedule", data.triggers?.crons],
      ["queue", data.queues?.producers], ["queue", data.queues?.consumers], ["secret", data.secrets_store_secrets],
    ]) if (Array.isArray(rows) && rows.length) add(need, "Wrangler " + need + " declaration");
    return;
  }
  const events = new Map([["HttpApi", "http"], ["Api", "http"], ["Schedule", "schedule"], ["ScheduleV2", "schedule"], ["SQS", "queue"]]);
  for (const resource of Object.values(data.Resources ?? {})) {
    if (knownTypes.has(resource.Type)) add(knownTypes.get(resource.Type), resource.Type);
    if (resource.Type === "AWS::Events::Rule" && resource.Properties?.ScheduleExpression) {
      add("schedule", "EventBridge scheduled rule");
    }
    if (resource.Type !== "AWS::Serverless::Function") continue;
    for (const event of Object.values(resource.Properties?.Events ?? {})) {
      if (events.has(event.Type)) add(events.get(event.Type), "SAM " + event.Type + " event");
    }
  }
}

const hints = [
  ["http", "Worker fetch handler", /\bfetch\s*\(\s*\w+\s*:\s*Request\b/],
  ["database", "D1 binding", /\b(?:D1Database|d1_databases)\b/],
  ["objects", "R2 binding", /\b(?:R2Bucket|r2_buckets)\b/],
  ["queue", "Queue binding", /\b(?:Queue\s*<|queues\s*:)/],
  ["schedule", "Scheduled handler or trigger", /\b(?:ScheduledController|ScheduledEvent|crons\s*:)/],
  ["secret", "Possible credential reference", /\benv\.[A-Z_0-9]*(?:TOKEN|PASSWORD|SECRET|API_KEY|PRIVATE_KEY)\b/],
];

const cloudflareHints = [
  ["http", "Worker configuration", /\b(?:Worker|worker|routes?)\s*(?:\(|:)/],
  ["database", "D1 configuration", /\b(?:D1|d1|d1Databases)\s*(?:\(|:)/],
  ["objects", "R2 configuration", /\b(?:R2|r2|r2Buckets?)\s*(?:\(|:)/],
  ["queue", "Queue configuration", /\b(?:Queue|queue)\s*\(/],
  ["schedule", "Schedule configuration", /\b(?:Cron|cron|scheduled)\s*(?:\(|:)/],
  ["secret", "Secret declaration", /\b(?:Secret|secret|secrets)\s*(?:\(|:)/],
];

export function discover(dir) {
  const evidence = [];
  const warnings = new Set(["Local hints only. Check the selected environment and live resources separately."]);
  const warn = message => warnings.add(message);
  let entries = 0, remaining = 8 * 1024 * 1024, stop = false;

  function inspect(path, name, source) {
    const json = /^(wrangler\.jsonc?|template\.json|sam\.json)$/.test(name);
    if (!json && !/\.(?:blasto|[cm]?[jt]s)$/.test(name)) return;
    const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
    let text;
    try {
      const stat = fstatSync(fd);
      if (!stat.isFile() || stat.nlink !== 1 || stat.size > Math.min(remaining, 262144)) {
        warn("Skipped large or linked files.");
        return;
      }
      remaining -= stat.size;
      const bytes = Buffer.alloc(stat.size);
      if (readSync(fd, bytes, 0, bytes.length, 0) !== bytes.length) throw Error("Changed file");
      text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    } finally {
      closeSync(fd);
    }
    const seen = new Set();
    function add(need, signal, line) {
      if (seen.has(signal)) return;
      if (evidence.length >= 256) { stop = true; return; }
      evidence.push({ need, source: line ? source + ":" + line : source, signal });
      seen.add(signal);
    }
    if (json) return config(name, text, add, warn);
    warn("Source matches are approximate. Verify them before choosing services.");
    const rules = name.endsWith(".blasto") ? [["http", "Blasto GET route", /^\s*@GET\s*\(/]] :
      name.startsWith("cloudflare.config.") ? [...hints, ...cloudflareHints] : hints;
    clean(text, false).split("\n").forEach((line, i) => {
      for (const [need, hint, pattern] of rules) if (pattern.test(line)) add(need, hint, i + 1);
    });
  }

  function visit(path, relative, depth) {
    // Re-check each directory immediately before opening. Reject aliases
    // rather than using the resolved target as a new root.
    if (!lstatSync(path).isDirectory() || realpathSync.native(path) !== path) throw Error("Directory changed");
    const handle = opendirSync(path);
    try {
      let entry;
      while (!stop && (entry = handle.readSync())) {
        if (++entries > 4096) { stop = true; break; }
        const name = entry.name;
        if (!/^[\w-][\w.-]*$/.test(name) || entry.isSymbolicLink() || skip.test(name) ||
            sensitive.test(name) || /\.(?:test|spec|min)\./.test(name)) continue;
        const child = join(path, name);
        try {
          if (entry.isDirectory()) {
            if (depth < 16) visit(child, relative + name + "/", depth + 1);
            else warn("Skipped deeply nested folders.");
          } else if (entry.isFile()) inspect(child, name, relative + name);
        } catch {
          warn("Some files were unreadable or invalid. Review the source manually.");
        }
      }
    } finally {
      handle.closeSync();
    }
  }

  try {
    if (typeof dir !== "string" || !dir.trim() || dir.split(/[\\/]/).includes("..")) {
      throw Error("Choose an unambiguous path");
    }
    const root = resolve(dir);
    const parents = [];
    for (let p = root; dirname(p) !== p; p = dirname(p)) parents.unshift(p);
    if (!parents.length || !parents.every(p => lstatSync(p).isDirectory())) throw Error("Invalid root");
    visit(root, "", 0);
  } catch {
    throw Error("Choose a readable project directory without symlinks.");
  }
  if (stop) warn("Scan limit reached. Review the remaining files separately.");
  evidence.sort((a, b) => a.source.localeCompare(b.source) || a.signal.localeCompare(b.signal));
  return { evidence, warnings: [...warnings] };
}
