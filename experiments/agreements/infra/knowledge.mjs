// Maintained by reviewers. Updating a page snapshot never edits this catalog.
import { createHash } from "node:crypto";

function page(provider, need, service, path, summary) {
  const host = provider === "aws" ? "docs.aws.amazon.com" : "developers.cloudflare.com";
  return Object.freeze({ provider, need, service, url: "https://" + host + path, summary });
}

export const catalog = Object.freeze([
  page("cloudflare", "http", "Workers", "/workers/",
    "Run the HTTP handler in a Worker. Review routes and access before exposing it."),
  page("cloudflare", "database", "D1", "/d1/",
    "Store relational data with SQLite semantics. Review the schema and migrations."),
  page("cloudflare", "objects", "R2", "/r2/",
    "Store files in a bucket. Choose access rules and retention."),
  page("cloudflare", "queue", "Queues", "/queues/",
    "Send messages to a consumer. Expect retries and handle duplicates."),
  page("cloudflare", "schedule", "Cron Triggers", "/workers/configuration/cron-triggers/",
    "Run a scheduled handler on a UTC timetable."),
  page("cloudflare", "secret", "Worker secrets", "/workers/configuration/secrets/",
    "Bind each secret by name and supply its value separately."),
  page("aws", "http", "Lambda + API Gateway HTTP APIs",
    "/apigateway/latest/developerguide/http-api-develop-integrations-lambda.html",
    "Route HTTP requests to Lambda. Review the event format and route authorization."),
  page("aws", "database", "DynamoDB", "/amazondynamodb/latest/developerguide/Introduction.html",
    "Plan key-value access and indexes. A SQL schema needs a separate data migration."),
  page("aws", "objects", "S3", "/AmazonS3/latest/userguide/Welcome.html",
    "Store files in a bucket. Review public access, permissions and retention."),
  page("aws", "queue", "SQS", "/AWSSimpleQueueService/latest/SQSDeveloperGuide/welcome.html",
    "Buffer messages for a consumer. Choose retry settings and handle duplicates."),
  page("aws", "schedule", "EventBridge Scheduler", "/scheduler/latest/UserGuide/what-is-scheduler.html",
    "Set a schedule, target, time zone and role for invoking the target."),
  page("aws", "secret", "Secrets Manager", "/secretsmanager/latest/userguide/intro.html",
    "Store secret values separately and restrict who can retrieve them."),
]);

const allowed = new Set(catalog.map(entry => entry.url));
const maxBytes = 1024 * 1024;

// Retain at most one short, plain title for human review. Never interpret HTML,
// embedded scripts, page instructions, or links as infrastructure settings.
function title(html) {
  const raw = /<title(?:\s[^>]{0,256})?>([^<>]{1,320})<\/title>/i.exec(html)?.[1];
  const text = raw?.replace(/[ \t\n\r]+/g, " ").trim();
  return text && /^[\p{L}\p{N} .,()'’:+/|\-–—]{1,160}$/u.test(text) ? text : null;
}

async function inspect(url, fetchPage) {
  const result = { url, checkedAt: new Date().toISOString(), status: "unavailable" };
  let reader;
  try {
    const response = await fetchPage(url, {
      method: "GET", redirect: "error", credentials: "omit", referrerPolicy: "no-referrer",
      headers: { Accept: "text/html" }, signal: AbortSignal.timeout(8000),
    });
    reader = response.body?.getReader();
    const type = response.headers.get("content-type")?.split(";")[0].trim().toLowerCase();
    if (!reader || response.status !== 200 || response.redirected || (response.url && response.url !== url) ||
        type !== "text/html" || Number(response.headers.get("content-length")) > maxBytes) return result;

    // Enforce the bound on decoded bytes even when Content-Length is absent.
    let size = 0;
    const bytes = [];
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      size += value.byteLength;
      if (size > maxBytes) return result;
      bytes.push(value);
    }
    if (!size) return result;
    const body = Buffer.concat(bytes);
    const excerpt = title(new TextDecoder("utf-8", { fatal: true }).decode(body));
    const digest = createHash("sha256").update(body).digest("hex");
    return { ...result, status: "reachable", digest, ...(excerpt ? { excerpt } : {}) };
  } catch {
    return result;
  } finally {
    reader?.cancel().catch(() => {});
  }
}

// Call only on explicit request. Check the entire selection before the first GET.
export async function refresh(entries = catalog, fetchPage = globalThis.fetch) {
  if (!Array.isArray(entries) || entries.length > catalog.length) throw Error("Invalid page selection");
  const urls = new Set();
  for (const entry of entries) {
    const url = entry?.url;
    if (!allowed.has(url) || urls.has(url)) throw Error("Choose distinct catalog URLs");
    urls.add(url);
  }
  const snapshots = [];
  for (const url of urls) snapshots.push(await inspect(url, fetchPage));
  return snapshots;
}
