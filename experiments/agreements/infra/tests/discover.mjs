import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { discover } from "../discover.mjs";

const temp = mkdtempSync(join(tmpdir(), "blasto-discovery-"));
const app = join(temp, "app");
const save = (name, code) => writeFileSync(join(app, name), code);
const marker = join(temp, "executed");
const needs = result => [...new Set(result.evidence.map(item => item.need))].sort();
try {
  mkdirSync(app);
  assert.equal(discover(app).evidence.length, 0);
  save("app.blasto", '// @GET("/unused")\n@GET("/do-not-copy", "value")');
  save("cloudflare.config.ts", [
    'import { writeFileSync } from "node:fs";',
    'writeFileSync(' + JSON.stringify(marker) + ', "wrong");',
    'interface Env { DATA: D1Database; FILE: R2Bucket; SEND: Queue<string> }',
    'const api = env.DO_NOT_COPY_API_KEY;',
    'const example = "ScheduledEvent"; /* crons: [] */',
  ].join("\n"));
  const script = discover(app);
  assert.deepEqual(needs(script), ["database", "http", "objects", "queue", "secret"]);
  assert.ok(script.evidence.some(r => r.source === "app.blasto:2"));
  assert.equal(existsSync(marker), false);
  assert.doesNotMatch(JSON.stringify(script), /do.not.copy/i);
  save("cloudflare.config.ts", [
    'const api = Worker("do-not-copy", { routes: [] });',
    'const db = D1("do-not-copy"); const store = R2("do-not-copy");',
    'const events = Queue("do-not-copy"); const secretValue = Secret("do-not-copy");',
    'const clock = Cron("do-not-copy");',
  ].join("\n"));
  const generated = discover(app);
  assert.deepEqual(needs(generated), ["database", "http", "objects", "queue", "schedule", "secret"]);
  assert.doesNotMatch(JSON.stringify(generated), /do.not.copy/i);
  save("cloudflare.config.ts", [
    'export default defineConfig({',
    '  bindings: { DATA: bindings.d1("do-not-copy"),',
    '    FILES: bindings.r2Bucket("do-not-copy"),',
    '    API: bindings.worker("do-not-copy") },',
    '  triggers: [triggers.scheduled("0 12 * * *")],',
    '  // bindings.queue("do-not-copy")',
    '});',
  ].join("\n"));
  const modern = discover(app);
  assert.deepEqual(modern.evidence.filter(row => row.source.startsWith("cloudflare.config.ts:"))
    .map(row => row.need), ["database", "objects", "http", "schedule"]);
  assert.doesNotMatch(JSON.stringify(modern), /do.not.copy/i);
  save("wrangler.jsonc", `{
    // No environment-specific bindings
    "env": {"stage":{"triggers":{"crons":["* * * * *"]}}},
    "vars": {"EXAMPLE": "https://do-not-copy.example/,}"},
    "d1_databases":[{"binding":"DO_NOT_COPY"}],
    "r2_buckets":[{}],
    "queues":{"consumers":[{}]},
    /* common schedule */ "triggers":{"crons":["0 12 * * *",]},
  }`);
  const worker = discover(app);
  assert.ok(worker.warnings.some(w => w.includes("environments")));
  assert.deepEqual(needs({ evidence: worker.evidence.filter(row => row.source === "wrangler.jsonc") }),
    ["database", "objects", "queue", "schedule"]);
  assert.doesNotMatch(JSON.stringify(worker), /do.not.copy/i);
  save("template.json", JSON.stringify({ Resources: {
    PrivateValue: { Type: "AWS::SecretsManager::Secret" },
    Store: { Type: "AWS::S3::Bucket" },
    Table: { Type: "AWS::DynamoDB::Table" },
    App: { Type: "AWS::Serverless::Function", Properties: {
      Events: { Web: { Type: "HttpApi" }, Timer: { Type: "Schedule" }, Work: { Type: "SQS" } },
    } },
  } }));
  assert.deepEqual(needs({ evidence: discover(app).evidence.filter(row => row.source === "template.json") }),
    ["database", "http", "objects", "queue", "schedule", "secret"]);
  const quiet = join(app, "quiet");
  mkdirSync(quiet);
  for (const name of [".env", ".env.ts", "secrets.js", "aws.credentials.ts", "check.spec.ts"]) {
    save("quiet/" + name, "const api = env.PRIVATE_API_KEY;");
  }
  for (const name of [".git", "node_modules", "vendor", "generated", "dist", "tests"]) {
    mkdirSync(join(quiet, name));
    save("quiet/" + name + "/app.blasto", "@GET(");
  }
  save("quiet/large.ts", "D1Database".padEnd(262145));
  save("quiet/wrangler.json", '{"do-not-copy": foobar}');
  if (process.platform !== "win32") {
    symlinkSync(app, join(quiet, "loop"));
    symlinkSync(join(app, "app.blasto"), join(quiet, "link.blasto"));
    assert.throws(() => discover(join(quiet, "loop")), /without symlinks/);
    assert.throws(() => discover(join(quiet, "loop", "quiet")), /without symlinks/);
    assert.throws(() => discover(join(quiet, "loop") + "/.."), /without symlinks/);
  }
  assert.throws(() => discover(""), /without symlinks/);
  const empty = discover(quiet);
  assert.deepEqual(empty.evidence, []);
  assert.doesNotMatch(JSON.stringify(empty), /do.not.copy/i);
  assert.ok(empty.warnings.some(w => w.includes("invalid")));
  assert.ok(empty.warnings.some(w => w.includes("large")));
  console.log("Offline discovery passed, including private values, link exclusions and invalid input.");
} finally {
  rmSync(temp, { recursive: true, force: true });
}
