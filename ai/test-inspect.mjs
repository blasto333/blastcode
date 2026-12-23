// Combined checkout only. Synthetic reports exercise the whole local review.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const cli = fileURLToPath(new URL("inspect.mjs", import.meta.url));
const sample = name => JSON.parse(readFileSync(new URL("../" + (name.endsWith(".blastospec") ? name : name + ".json"), import.meta.url)));
const secret = "PRIVATE_OWNER_NOTE";
const cwd = mkdtempSync(join(tmpdir(), "blasto-inspect-"));

function inspect(status, { spec, target, report, review, replies }, questions = []) {
  const [base, measured, local, ...saved] = [spec, report, review, ...replies].map((data, i) => {
    const path = join(cwd, i + ".json");
    writeFileSync(path, typeof data === "string" ? data : JSON.stringify(data));
    return path;
  });
  const args = [cli, base, "--target", target, measured, "--review", local, ...saved];
  const run = spawnSync(process.execPath, args, { cwd, encoding: "utf8", timeout: 15000, env: {} });
  if (run.error) throw run.error;
  assert.ok(!(run.stdout + run.stderr).includes(secret));
  assert.equal(run.status, status, run.stderr);
  if (status === 1) {
    assert.equal(run.stdout, "");
    assert.ok(run.stderr.trim());
    return;
  }
  assert.equal(run.stderr, "");
  const result = JSON.parse(run.stdout);
  const { observations } = result;
  assert.deepEqual(result, {
    state: status === 4 ? "mismatch" : "examples-match",
    operation: spec.operation, revision: spec.revision, target, observations, questions,
  });
  assert.ok(Array.isArray(observations) && observations.every(line => typeof line === "string"));
  assert.equal(observations.length, spec.examples.length);
  return observations.join("\n");
}

try {
  const full = sample("ai/room-reply");
  const review = sample("ai/room-review");
  const report = sample("spec/room-results-v2");
  const room = { spec: sample("spec/room.blastospec"), target: "python", report, review, replies: [full] };
  room.spec.examples[1].rule = secret;
  const [start, two] = review.covered;
  const reversed = { ...review, covered: [two, start] };
  const match = inspect(0, { ...room, review: reversed }, [sample("spec/room-proposal")]);
  assert.match(match, /0 arrivals.*5 seats left.*Match/);
  assert.match(match, /2 arrivals.*3 seats left.*3 seats left.*Match/);
  const again = { ...full, scenario: "again", inputs: start.inputs };
  assert.equal(inspect(0, { ...room, replies: [again] }), match);
  assert.equal(inspect(0, { ...room, review: { ...review, deferred: [full.inputs] } }), match);

  const [first, second] = report.results;
  const wrong = { ...room, report: { ...report, results: [{ ...second, actual: 4 }, first] } };
  assert.match(inspect(4, wrong), /2 arrivals.*3 seats left.*4 seats left.*Mismatch/);
  // An invalid final reply invalidates even a batch that would otherwise stay quiet.
  for (const run of [room, wrong]) {
    inspect(1, { ...run, replies: [full, { ...full, answer: secret }] });
    inspect(1, { ...run, replies: [full, "{" + secret] });
  }
  inspect(1, { ...room, replies: [] });
  inspect(1, { ...room, replies: Array(65).fill(full) });
  inspect(1, { ...room, replies: [{ ...full, revision: 2 }] });
  inspect(1, { ...room, replies: [sample("ai/reply")] });
  inspect(1, { ...room, target: "blasto-worker" });
  inspect(1, { ...room, target: "sqlite", report: { ...report, target: "sqlite" } });
  inspect(1, { ...room, report: { ...report, results: [first, { ...second, inputs: { guests: 3 } }] } });
  inspect(1, { ...room, report: { ...report, revision: 2 } });
  inspect(1, { ...room, report: { ...report, note: secret } });
  for (const change of [
    { revision: 2 }, { operation: "shop.price.v1" }, { note: secret }, { covered: [start] },
    { covered: [start, two, { id: "extra", inputs: full.inputs }] },
    { covered: [start, { ...two, id: "renamed" }] },
    { covered: [{ ...start, inputs: two.inputs }, { ...two, inputs: start.inputs }] },
  ]) inspect(1, { ...room, review: { ...review, ...change } });

  const spec = sample("spec/shop.blastospec");
  const sale = sample("ai/reply");
  const results = [
    { id: "discount", inputs: { pct: 20, cents: 500 }, actual: 400 },
    { id: "empty", inputs: { pct: 20, cents: 0 }, actual: 0 },
  ];
  const target = "blasto-worker";
  const measured = { version: 2, operation: "shop.price.v1", revision: 1, target,
    inputs: spec.inputs, output: spec.output, results };
  const shop = {
    spec, target, report: measured, review: sample("ai/review"), replies: [sample("ai/rounding-reply"), sale],
  };
  assert.match(inspect(0, shop, [sample("spec/proposal")]), /500 cents.*20% off.*400 cents.*Match/);
  const later = { ...shop.review, deferred: [{ pct: 100, cents: 500 }] };
  inspect(0, { ...shop, review: later }, [sample("spec/rounding-proposal")]);
  results[0].actual = 399;
  assert.match(inspect(4, shop), /500 cents.*400 cents.*399 cents.*Mismatch/);
  console.log("Checked class and shop inspections, unanswered questions and stale inputs.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
