// Exercise the public commands against real, locally compiled routes. All model
// output is fixture data. No credentials, local model or cloud account needed.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { withWorker } from "../../tests/local-worker.mjs";

const here = name => fileURLToPath(new URL("../" + name, import.meta.url));
const cli = resolve(process.argv[2] ?? here("../../../target/release/blasto"));
const source = here("../../../examples/web.blasto");
const cwd = mkdtempSync(join(tmpdir(), "blasto setup-"));
const path = file => join(cwd, file);
const read = file => JSON.parse(readFileSync(file, "utf8"));
const save = (name, data) => writeFileSync(path(name), JSON.stringify(data));
const sample = here("example.json");
const reply = here("reply.json");
const example = read(sample);
const suggestion = read(reply);
const candidate = "suggested/candidate.json";

function run(args, status = 0, answers = []) {
  const flags = args[0] === "start" ? [] : ["--cli", cli];
  const result = spawnSync(process.execPath, [here("setup.mjs"), ...args, ...flags], {
    cwd, input: answers.length ? answers.join("\n") + "\n" : "",
    timeout: 120000, encoding: "utf8",
  });
  if (result.error) throw result.error;
  assert.equal(result.status, status, args[0] + " failed\n" + result.stderr + result.stdout);
  if (status === 1) return result.stderr;
  return result.stdout ? JSON.parse(result.stdout) : undefined;
}

try {
  run(["start", example.name, example.goal, "blank.json"]);
  const blank = read(path("blank.json"));
  assert.deepEqual(blank.promises, []);
  const pending = run(["check", source, "blank.json"], 3);
  assert.equal(pending.state, "review-needed");
  assert.ok(pending.questions.some(q => q.includes("/price")));
  const schema = run(["schema", source, "blank.json"]);
  assert.equal(schema.additionalProperties, false);
  const cases = schema.properties.promises.items.oneOf;
  const price = cases.find(c => c.properties.path.const === "/price");
  assert.equal(price.properties.inputs.properties.pct.maximum, 100);
  const focus = run(["schema", source, "blank.json", "--route", "/price"]);
  assert.deepEqual(focus.properties.promises.items.oneOf, [price]);
  run(["suggest", source, "blank.json", "escaped", "--route", "/", "--reply", reply], 1);
  run(["schema", source, "blank.json", "--route", "/missing"], 1);

  // Advice can propose cases but cannot run commands, pick a path outside
  // the compiled routes, change thresholds or quietly replace a saved rule.
  for (const change of [
    { deploy: true }, { promises: [{ ...suggestion.promises[0], path: "/private" }] },
    { promises: [{ ...suggestion.promises[0], inputs: { cents: 1, pct: 101 } }] },
  ]) {
    save("bad.json", { ...suggestion, ...change });
    run(["suggest", source, sample, "unsafe", "--reply", "bad.json"], 1);
    assert.ok(!existsSync(path("unsafe")));
  }
  save("contradiction.json", { ...suggestion, promises: [{ ...suggestion.promises[0], expected: 401 }] });
  run(["suggest", source, sample, "contradiction", "--reply", "contradiction.json"]);
  const conflict = read(path("contradiction/candidate.json"));
  assert.deepEqual(conflict.promises, example.promises);
  assert.ok(conflict.questions.length > suggestion.questions.length);

  const proposed = run(["suggest", source, "blank.json", "suggested", "--reply", reply]);
  assert.equal(proposed.state, "suggestion-only");
  assert.deepEqual(read(path("suggested/advice.json")), suggestion);
  const draft = read(path(candidate));
  assert.deepEqual(draft.promises, []);
  assert.deepEqual(draft.suggestions, suggestion.promises);
  assert.deepEqual(read(path("blank.json")), blank);
  run(["build", source, candidate, "blocked"], 3);
  assert.ok(!existsSync(path("blocked")));

  const review = (name, decision) => run(["interview", source, candidate, name], 0,
    ["Empty orders cost zero.", decision, "Welcome the visitor.", "Hello, Blasto!", ""]);
  review("deferred.json", "defer");
  assert.deepEqual(read(path("deferred.json")).suggestions, suggestion.promises);
  run(["check", source, "deferred.json"], 3);
  review("rejected.json", "reject");
  const rejected = read(path("rejected.json"));
  assert.ok(!rejected.suggestions?.length);
  assert.ok(!rejected.promises.some(p => p.path === "/price"));
  run(["check", source, "rejected.json"], 3);
  review("reviewed.json", "accept");
  const approved = read(path("reviewed.json"));
  assert.deepEqual(approved.routes, example.routes);
  assert.deepEqual(approved.promises.find(p => p.path === "/price"), suggestion.promises[0]);
  assert.ok(!approved.suggestions?.length);
  assert.deepEqual(approved.questions, []);
  assert.equal(approved.decisions[0].answer, "Empty orders cost zero.");
  assert.deepEqual(read(path(candidate)), draft);
  run(["interview", source, candidate, "unfinished.json"], 1, ["defer"]);
  assert.ok(!existsSync(path("unfinished.json")));

  const checked = run(["check", source, "reviewed.json", "--against", sample]);
  assert.equal(checked.state, "examples-match");
  assert.deepEqual(checked.results, Array(2).fill({ cloudflare: true, aws: true }));
  const built = run(["build", source, "reviewed.json", "preview", "--against", sample]);
  assert.deepEqual(built, checked);
  assert.deepEqual(read(path("preview/report.json")), built);
  assert.deepEqual(readdirSync(path("preview")).sort(), ["aws", "cloudflare", "report.json"]);
  assert.deepEqual(readFileSync(path("preview/aws/runtime/program.wasm")),
    readFileSync(path("preview/cloudflare/runtime/program.wasm")));
  assert.equal(read(path("preview/cloudflare/wrangler.jsonc")).workers_dev, false);
  assert.ok(read(path("preview/aws/template.json")).Resources.App);
  if (process.argv[3]) {
    await withWorker(resolve(process.argv[3]), path("preview/cloudflare/wrangler.jsonc"), async (url, signal) => {
      for (const { path, inputs, expected } of approved.promises) {
        const request = new URL(path, url);
        request.search = new URLSearchParams(inputs);
        const response = await fetch(request, { signal, redirect: "error" });
        assert.equal(response.status, 200);
        const route = approved.routes.find(r => r.path === path);
        assert.deepEqual(await response.json(), { [route.field]: expected });
      }
    });
  }
  run(["build", source, "reviewed.json", "preview"], 1);
  assert.deepEqual(read(path("preview/report.json")), built);

  // A changed example cannot become its own evidence. A changed implementation
  // must fail independently on both adapters even with unchanged signatures.
  const altered = structuredClone(approved);
  altered.promises.find(row => row.path === "/price").expected++;
  save("changed.json", altered);
  const changed = run(["build", source, "changed.json", "changed", "--against", "reviewed.json"], 3);
  assert.ok(changed.changed.length);
  assert.ok(!existsSync(path("changed")));
  save("lost.json", { ...approved, decisions: [] });
  assert.ok(run(["check", source, "lost.json", "--against", "reviewed.json"], 3).changed.length);
  const original = readFileSync(source, "utf8");
  writeFileSync(path("wrong.blasto"), original.replace('return "Hello, Blasto!";', 'return "Oops";'));
  const mismatch = run(["build", "wrong.blasto", sample, "wrong"], 4);
  assert.equal(mismatch.state, "mismatch");
  assert.deepEqual(mismatch.failedExamples, [{ example: 1, path: "/" }]);
  assert.deepEqual(mismatch.results[0], { cloudflare: false, aws: false });
  assert.ok(!existsSync(path("wrong")));
  writeFileSync(path("drift.blasto"), original.replace("pct <= 100", "pct <= 99"));
  assert.match(run(["check", "drift.blasto", sample], 1), /routes changed/);
  writeFileSync(path("broken.blasto"), "function broken(");
  run(["build", "broken.blasto", sample, "failed"], 1);
  assert.ok(!existsSync(path("failed")));
  assert.ok(!readdirSync(cwd).some(entry => entry.startsWith(".blasto-preview-")));
  console.log("Setup CLI passed. Human choices, stale routes and both local adapters checked.");
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
