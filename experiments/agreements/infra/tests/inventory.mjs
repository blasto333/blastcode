import assert from "node:assert/strict";
import {
  linkSync, mkdirSync, mkdtempSync, readdirSync, rmSync, symlinkSync, unlinkSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { inventory } from "../inventory.mjs";

const temp = mkdtempSync(join(tmpdir(), "blasto-inventory-"));
const dir = join(temp, "reports");
const save = (key, data) => writeFileSync(join(dir, key + ".json"), typeof data === "string" ? data : JSON.stringify(data));
const cf = () => inventory(dir, "cloudflare");
const aws = () => inventory(dir, "aws");
const hidden = "SENSITIVE_NEVER_PRINT";
const absent = () => {
  const snapshot = cf();
  assert.ok(snapshot.warnings.some(w => w.startsWith("d1.json unknown")));
  assert.ok(!snapshot.found.some(r => r.kind === "D1"));
  assert.ok(!JSON.stringify(snapshot).includes(hidden));
};

try {
  mkdirSync(dir);
  assert.equal(cf().warnings.length, 5);
  assert.throws(() => inventory(dir, "constructor"), /Choose/);
  save("workers", [{ name: "poster", settings: { key: hidden } }]);
  save("d1", { success: true, result: [{ name: "letters", uuid: hidden }], result_info: { total_count: 1 } });
  save("buckets", { success: true, result: { buckets: [{ name: "images", location: hidden }] } });
  save("queues", [{ queue_name: "postbox", queue_id: hidden }]);
  save("schedules", { success: true, result: { schedules: [{ cron: "0 12 * * *" }] } });
  save("ignored", { key: hidden });
  const files = readdirSync(dir);
  assert.deepEqual(cf(), {
    found: [
      { need: "http", kind: "Worker", name: "poster" },
      { need: "database", kind: "D1", name: "letters" },
      { need: "objects", kind: "R2", name: "images" },
      { need: "queue", kind: "Queues", name: "postbox" },
      { need: "schedule", kind: "Cron Trigger", name: "0 12 * * *" },
    ], warnings: [],
  });
  assert.deepEqual(readdirSync(dir), files);
  linkSync(join(dir, "d1.json"), join(temp, "linked"));
  absent();
  unlinkSync(join(temp, "linked"));
  for (const invalid of [
    "{", null, {}, '{"success":false,"success":true,"result":[]}', "x".repeat(1024 * 1024 + 1),
    { success: false, result: [], errors: [{ message: hidden }] },
    ...[{ page: 2 }, { count: 2 }, { total_pages: 2 }, { total_count: 3 }, { cursors: { after: hidden } }].map(
      result_info => ({ success: true, result: [{ name: "letters" }], result_info })),
    [{ name: "valid" }, { id: hidden }],
    ...["arn:aws:" + hidden, "../" + hidden, "123456789012", "a".repeat(32), "x\nx", "ASIA" + "A".repeat(16),
      "ghp_" + hidden, "github_pat_" + hidden, "sk-test-" + hidden]
      .map(name => [{ name }]),
  ]) {
    save("d1", invalid);
    absent();
  }
  unlinkSync(join(dir, "d1.json"));
  symlinkSync(join(dir, "workers.json"), join(dir, "d1.json"));
  absent();
  symlinkSync(dir, join(temp, "linked"));
  assert.equal(inventory(join(temp, "linked"), "cloudflare").found.length, 0);

  save("functions", { Functions: [{ FunctionName: "preview", Environment: { Variables: { secret: hidden } } }] });
  save("tables", { TableNames: ["messages"] });
  save("buckets", { Buckets: [{ Name: "media" }] });
  save("queues", { QueueUrls: ["https://sqs.us-east-1.amazonaws.com/000000000000/outgoing.fifo"] });
  save("schedules", { Schedules: [{ Name: "daily", Arn: hidden }] });
  assert.deepEqual(aws().found.map(r => r.name), ["preview", "messages", "media", "outgoing.fifo", "daily"]);
  assert.deepEqual(aws().warnings, []);
  assert.doesNotMatch(JSON.stringify(aws()), /SENSITIVE|000000000000/);
  save("queues", { QueueUrls: ["https://other.invalid/" + hidden] });
  save("functions", { Functions: [], NextMarker: hidden });
  save("tables", { TableNames: [], LastEvaluatedTableName: hidden });
  save("buckets", { Buckets: [], NextContinuationToken: hidden });
  save("schedules", { Schedules: [], NextToken: hidden });
  assert.equal(aws().warnings.length, 5);
  assert.equal(aws().found.length, 0);
  assert.doesNotMatch(JSON.stringify(aws()), /SENSITIVE/);
  console.log("Offline inventory passed. Checked safe names, pagination, unsupported exports and symlinks.");
} finally {
  rmSync(temp, { force: true, recursive: true });
}
