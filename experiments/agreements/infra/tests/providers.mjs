import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { aws } from "../aws.mjs";
import { cloudflare } from "../cloudflare.mjs";

const minimal = { name: "preview", needs: ["http"] };
const app = { name: "preview", needs: ["http", "database", "objects", "queue", "schedule"],
  cron: "15 12 * * *", secrets: ["EXAMPLE_KEY"] };
const sam = plan => JSON.parse(plan.files["template.json"]).Resources;
const wrangler = plan => JSON.parse(plan.files["wrangler.jsonc"]);
assert.deepEqual(Object.keys(sam(aws(minimal))).sort(), ["App", "HttpApi"]);
for (const key of ["d1_databases", "r2_buckets", "queues", "triggers"]) {
  assert.equal(wrangler(cloudflare(minimal))[key], undefined);
}

const amazon = aws(app), cloud = cloudflare(app);
for (const plan of [amazon, cloud]) {
  assert.doesNotMatch(JSON.stringify(plan.files), /EXAMPLE_KEY/);
  assert.match(plan.notes.join(" "), /EXAMPLE_KEY/);
}
const { App, HttpApi, Database, Objects, Queue } = sam(amazon);
const fn = App.Properties;
assert.deepEqual(HttpApi.Properties.Auth, { EnableIamAuthorizer: true, DefaultAuthorizer: "AWS_IAM" });
assert.equal(fn.Policies, undefined);
assert.equal(fn.Role, undefined);
assert.equal(fn.FunctionUrlConfig, undefined);
assert.deepEqual(Object.keys(fn.Events).sort(), ["Daily", "Root", "Routes"]);
for (const route of [fn.Events.Root, fn.Events.Routes]) {
  assert.equal(route.Type, "HttpApi");
  assert.equal(route.Properties.Method, "GET");
  assert.equal(route.Properties.Auth, undefined);
  assert.deepEqual(route.Properties.ApiId, { Ref: "HttpApi" });
}
assert.equal(fn.Events.Daily.Properties.State, "DISABLED");
assert.equal(fn.Events.Daily.Properties.ScheduleExpression, "cron(15 12 * * ? *)");
assert.equal(fn.Events.Daily.Properties.ScheduleExpressionTimezone, "UTC");
assert.equal(Database.Type, "AWS::DynamoDB::Table");
assert.equal(Queue.Properties.SqsManagedSseEnabled, true);
assert.deepEqual(Objects.Properties.PublicAccessBlockConfiguration, {
  BlockPublicAcls: true, BlockPublicPolicy: true, IgnorePublicAcls: true, RestrictPublicBuckets: true,
});
assert.deepEqual(fn.Environment.Variables, { DB: { Ref: "Database" }, OBJECTS: { Ref: "Objects" }, QUEUE: { Ref: "Queue" } });

const config = wrangler(cloud);
assert.equal(config.workers_dev, false);
assert.equal(config.preview_urls, false);
assert.equal(config.routes, undefined);
assert.equal(config.dev.ip, "127.0.0.1");
assert.equal(config.d1_databases[0].binding, "DB");
assert.equal(config.r2_buckets[0].binding, "OBJECTS");
assert.equal(config.queues.producers[0].binding, "QUEUE");
assert.equal(config.queues.consumers, undefined);
assert.deepEqual(config.triggers.crons, [app.cron]);

// Load the real host modules against a synthetic handler. No cloud SDK or network.
async function load(plan) {
  const dir = mkdtempSync(join(tmpdir(), "blasto-provider-"));
  try {
    mkdirSync(join(dir, "runtime"));
    writeFileSync(join(dir, "runtime/worker.mjs"), `
      export function handle(req) {
        return Response.json({ url: req.url, headers: Object.fromEntries(req.headers) });
      }`);
    const path = join(dir, "index.mjs");
    writeFileSync(path, plan.files["index.mjs"]);
    return await import(pathToFileURL(path));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
const { handler } = await load(amazon);
const event = { version: "2.0", requestContext: { http: { method: "GET" } }, rawPath: "/api/test",
  rawQueryString: "x=5&x=4", headers: { authorization: "synthetic" } };
const reply = await handler(event);
assert.equal(reply.statusCode, 200);
assert.deepEqual(JSON.parse(reply.body), { url: "https://blasto.invalid/api/test?x=5&x=4", headers: {} });
for (const rawPath of ["/api/../test", "//other", "/%2f", "/test?", "/a\\b"]) {
  assert.equal((await handler({ ...event, rawPath })).statusCode, 400);
}
for (const rawQueryString of ["x=1#2", "x=1\n", "x=%31"]) {
  assert.equal((await handler({ ...event, rawQueryString })).statusCode, 400);
}
assert.equal((await handler({ ...event, body: "unexpected" })).statusCode, 400);
assert.equal((await handler({ ...event, requestContext: { http: { method: "POST" } } })).statusCode, 405);
await assert.rejects(handler({ source: "aws.scheduler" }));
await assert.rejects(handler({ Records: [] }));

const { default: worker } = await load(cloud);
assert.equal(worker.fetch(new Request("http://localhost/test")).status, 200);
assert.equal(worker.fetch(new Request("https://localhost.example/test")).status, 403);
let stopped = false;
assert.throws(() => worker.scheduled({ noRetry() { stopped = true; } }), /no scheduled job/);
assert.ok(stopped);
console.log("Checked offline AWS and Cloudflare plans, access limits and unsupported events.");
