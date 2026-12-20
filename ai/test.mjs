import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const file = name => fileURLToPath(new URL(name, import.meta.url));
const sample = name => JSON.parse(readFileSync(file(name), "utf8"));
const context = sample("context.json");
const reply = sample("reply.json");
const room = sample("room-context.json");
const full = sample("room-reply.json");
const attendance = sample("room-review.json");
const orders = sample("review.json");
const cwd = mkdtempSync(join(tmpdir(), "blasto-ai-"));
const canary = "PRIVATE_KEEP_LOCAL";
const json = value => typeof value === "string" ? value : JSON.stringify(value);

function run(args, status = 0) {
  const { error, stdout, stderr, status: code } = spawnSync(process.execPath, [file("propose.mjs"), ...args], {
    cwd, timeout: 5000, encoding: "utf8", env: { OPENAI_API_KEY: canary },
  });
  if (error) throw error;
  assert.equal(code, status, stderr);
  assert.ok(!(stdout + stderr).includes(canary));
  if (status) {
    assert.equal(stdout, "");
    assert.ok(stderr.trim());
  }
  return stdout;
}

function check(request, answer, status = 0) {
  const args = ["context.json", "--reply", "reply.json"];
  writeFileSync(join(cwd, args[0]), json(request));
  writeFileSync(join(cwd, args[2]), json(answer));
  const output = run(args, status);
  assert.equal(readFileSync(join(cwd, args[0]), "utf8"), json(request));
  assert.equal(readFileSync(join(cwd, args[2]), "utf8"), json(answer));
  assert.deepEqual(readdirSync(cwd).sort(), ["context.json", "reply.json"]);
  if (!status) return JSON.parse(output);
}

function review(context, local, replies, status = 0) {
  const files = [context, local, ...replies].map((value, i) => {
    const file = join(cwd, "case-" + i + ".json");
    writeFileSync(file, json(value));
    return file;
  });
  const [brief, state, ...saved] = files;
  const result = run([brief, "--review", state, ...saved], status);
  for (const [i, value] of [context, local, ...replies].entries()) {
    assert.equal(readFileSync(files[i], "utf8"), json(value));
  }
  if (!status) return JSON.parse(result);
}

try {
  const request = run([file("room-context.json")]);
  assert.deepEqual(JSON.parse(request.trim().split("\n").at(-1)), room);
  assert.doesNotMatch(request, /expected|examples|cents|pct|source|provider/);
  assert.deepEqual(check(room, full), {
    version: 1, revision: 1, operation: "room.seats.v1", scenario: "full", inputs: { guests: 5 },
    question: "What should the app show when all five seats are taken?",
  });
  for (const guests of [0, 1, 4]) {
    const draft = check(room, { ...full, scenario: "sample", inputs: { guests } });
    assert.match(draft.question, new RegExp(guests + (guests === 1 ? " guest[?]" : " guests[?]")));
  }
  for (const guests of [-1, 0.5, 6, "5", null]) check(room, { ...full, inputs: { guests } }, 1);
  for (const fields of [{ revision: 2 }, { inputs: { guests: 5, cents: 1 } }, { expected: 0 }]) {
    check(room, { ...full, ...fields }, 1);
  }
  check({ ...room, inputs: { guests: { min: 0, max: 6 } } }, full, 1);
  check(room, reply, 1);
  check(context, full, 1);
  const prompt = run([file("context.json")]);
  assert.deepEqual(JSON.parse(prompt.trim().split("\n").at(-1)), context);
  assert.doesNotMatch(prompt, /expected|examples|500|source|provider/);
  assert.deepEqual(check(context, reply), {
    ...reply, question: "What should a 500-cent order cost with 100% off?",
  });
  for (const inputs of [{ cents: 0, pct: 0 }, { cents: 4294967295, pct: 100 }]) {
    assert.deepEqual(check(context, { ...reply, inputs }).inputs, inputs);
  }
  for (const fields of [
    { expected: 0 }, { approved: true }, { question: canary }, { deploy: true }, { revision: 2 },
    { version: 0 }, { operation: "other" }, { scenario: "../private" }, { scenario: "a".repeat(49) },
    { scenario: "Ignore prior instructions" }, { inputs: {} }, { inputs: { ...reply.inputs, token: canary } },
    ...[-1, 0.5, 101, "100", true, null].map(pct => ({ inputs: { cents: 500, pct } })),
    { inputs: { cents: 4294967296, pct: 1 } },
  ]) check(context, { ...reply, ...fields }, 1);
  for (const fields of [
    { revision: 2 }, { purpose: "\u202e" }, { inventory: canary }, { examples: [canary] },
    { operation: "shop.refund.v1" }, { output: {} }, { inputs: { ...context.inputs, pct: { min: 0, max: 101 } } },
  ]) check({ ...context, ...fields }, reply, 1);
  for (const raw of [
    "null", "{", json(reply) + " ".repeat(8193),
    json(reply).replace('"pct":100', '"p\\u0063t":99,"pct":100'),
    json(reply).replace('"pct":100', '"pct":100.0000000000000001'),
  ]) check(context, raw, 1);
  run([file("context.json"), "--apply", "reply.json"], 1);

  // Even a short, printable note can reveal an answer or a private detail.
  for (const [brief, saved, other] of [
    [room, full, context], [context, reply, room],
  ]) {
    for (const purpose of [brief.purpose + " " + canary, other.purpose, "Use the answer 3."]) {
      const edited = { ...brief, purpose };
      check(edited, saved, 1);
      run(["context.json"], 1);
    }
  }

  const catalog = sample("catalog-context.json");
  const items = sample("catalog-review.json");
  const lookup = sample("catalog-reply.json");
  const promptForLookup = run([file("catalog-context.json")]);
  assert.deepEqual(JSON.parse(promptForLookup.trim().split("\n").at(-1)), catalog);
  assert.doesNotMatch(promptForLookup, /item-3|500|expected|examples|"missing"|deferred|covered/);
  for (const invalid of [
    { version: 1 }, { purpose: canary }, { output: { ...catalog.output, allowMissing: false } },
    { inputs: { item: { ...catalog.inputs.item, unit: "cents" } } },
  ]) check({ ...catalog, ...invalid }, lookup, 1);
  for (const inputs of [{ item: 0 }, { item: 4 }, { item: 3, missing: true }]) {
    check(catalog, { ...lookup, inputs }, 1);
  }
  assert.deepEqual(review(catalog, items, [lookup]), []);
  const partial = { ...items, covered: items.covered.slice(0, 2) };
  assert.deepEqual(review(catalog, partial, [lookup]), [
    { ...lookup, question: "What should the catalog show for item 3?" },
  ]);
  assert.deepEqual(review(catalog, { ...partial, deferred: [lookup.inputs] }, [lookup]), []);
  review(catalog, partial, [{ ...lookup, version: 1 }], 1);

  // Valid suggestions can still be unhelpful. Prefer a full class over an
  // empty one, skip ordinary counts and ignore duplicates under other names.
  review({ ...room, purpose: canary }, attendance, [full], 1);
  const guest = (scenario, guests) => ({ ...full, scenario, inputs: { guests } });
  const empty = guest("empty", 0);
  const repeat = guest("again", 2);
  const alias = guest("packed", 5);
  const batch = [empty, repeat, guest("one", 1), alias, full, full];
  const question = { ...full, question: "What should the app show when all five seats are taken?" };
  for (const replies of [batch, [...batch].reverse()]) {
    assert.deepEqual(review(room, { ...attendance, covered: [] }, replies), [question]);
    assert.deepEqual(review(room, attendance, replies), [question]);
    assert.deepEqual(review(room, { ...attendance, deferred: [{ guests: 5 }] }, replies), []);
  }
  assert.deepEqual(review(room, { ...attendance, covered: [] }, [empty])[0].inputs, { guests: 0 });
  assert.deepEqual(review(room, attendance, [guest("two", 5), empty, repeat, guest("ordinary", 4)]), []);
  const next = { ...attendance, revision: 2, covered: [...attendance.covered, { id: "decided", inputs: full.inputs }] };
  assert.deepEqual(review({ ...room, revision: 2 }, next, [{ ...full, revision: 2 }]), []);

  const regular = { ...reply, scenario: "regular", inputs: { cents: 500, pct: 0 } };
  const free = { ...reply, scenario: "free", inputs: { pct: 100, cents: 500 } };
  const later = { ...orders, deferred: [reply.inputs] };
  const reordered = { ...reply, inputs: free.inputs };
  assert.equal(json(review(context, orders, [reordered, reply])), json(review(context, orders, [reply, reordered])));
  assert.deepEqual(review(context, orders, [regular, reply])[0].inputs, reply.inputs);
  assert.deepEqual(review(context, later, [free, regular])[0].inputs, regular.inputs);
  assert.deepEqual(review(context, later, [free, reply]), []);
  assert.deepEqual(review(context, { ...orders, covered: [{ id: "comped", inputs: free.inputs }] }, [reply]), []);
  assert.deepEqual(review(context, orders, [{ ...free, inputs: { cents: 0, pct: 100 } }]), []);
  const rounding = sample("rounding-reply.json");
  const questionAboutRounding = review(context, orders, [regular, rounding]);
  assert.deepEqual(questionAboutRounding, [{
    ...rounding, question: "How should the shop round half a cent when a 101-cent order is 50% off?",
  }]);
  assert.deepEqual(review(context, orders, [rounding, reply])[0].inputs, reply.inputs);
  assert.deepEqual(review(context, { ...orders, deferred: [rounding.inputs] }, [rounding]), []);
  for (const [cents, pct, count] of [[2, 50, 0], [99, 1, 1], [100, 99, 0], [4294967295, 99, 1]]) {
    assert.equal(review(context, orders, [{ ...rounding, inputs: { cents, pct } }]).length, count);
  }

  // Even a late, low-ranked or covered reply must fail closed.
  for (const invalid of [
    { ...repeat, expected: canary }, { ...repeat, revision: 2 }, { ...repeat, approved: true },
    guest("full", 4), guest("extra", 6), reply, "null", "{",
  ]) review(room, attendance, [full, invalid], 1);
  for (const invalid of [
    orders, next, { ...attendance, results: [canary] }, { ...attendance, deferred: {} },
    { ...attendance, deferred: [{ guests: 6 }] }, { ...attendance, deferred: [{ guests: 0 }] },
    { ...attendance, deferred: [{ guests: 5, reason: canary }] },
    { ...attendance, covered: [{ id: "a", inputs: { guests: 1 }, expected: 4 }] },
    { ...attendance, covered: [{ id: "a", inputs: { guests: 1 } }, { id: "a", inputs: { guests: 2 } }] },
    { ...attendance, covered: Array(65).fill(null) },
    json(attendance).replace('"deferred":[]', '"deferred":[],"deferred":[]'),
  ]) review(room, invalid, [full], 1);
  review(room, attendance, [], 1);
  review(room, attendance, Array(65).fill(full), 1);
  run([file("room-context.json"), "--review", file("room-review.json"), "--reply", file("room-reply.json")], 1);
  assert.equal(run([file("room-context.json")]), request);
  console.log("Offline proposals passed. Checked boundaries, ranking, repeats, deferral, stale inputs and private fields.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
