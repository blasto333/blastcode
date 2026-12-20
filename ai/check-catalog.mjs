// Combined checkout only. A missing price is a successful lookup. A failed
// run must leave no report, even if earlier cases succeeded.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";

const root = fileURLToPath(new URL("../", import.meta.url));
const read = name => JSON.parse(readFileSync(join(root, name), "utf8"));
function run(status, [bin, ...args], plan) {
  const result = spawnSync(bin, args, {
    cwd: root, input: JSON.stringify(plan), encoding: "utf8", timeout: 10000,
  });
  if (result.error) throw result.error;
  assert.equal(result.status, status, args.join(" ") + "\n" + result.stderr);
  return result.stdout;
}
const node = (status, ...args) => JSON.parse(run(status, [process.execPath, ...args]));

export function checkCatalog() {
  const work = mkdtempSync(join(tmpdir(), "blasto-catalog-"));
  let next = 0;
  function save(data) {
    const path = join(work, ++next + ".json");
    writeFileSync(path, JSON.stringify(data), { flag: "wx" });
    return path;
  }
  try {
    const spec = "spec/catalog.json";
    const context = "ai/catalog-context.json";
    const local = "ai/catalog-review.json";
    const checker = "spec/check.mjs";
    const header = { version: 3, operation: "catalog.price.v1", revision: 1 };
    const { examples, ...brief } = read(spec);
    assert.ok(isDeepStrictEqual(read(context), brief), "Review the catalog context locally.");
    const plan = node(0, checker, spec, "--plan");
    const cases = [1, 2, 3].map(item => ({ id: "item-" + item, inputs: { item } }));
    const sorted = rows => rows.toSorted((a, b) => a.inputs.item - b.inputs.item);
    assert.deepEqual({ ...plan, cases: sorted(plan.cases) },
      { ...header, inputs: brief.inputs, output: brief.output, cases });

    const python = ["python3", "-I", "spec/measure.py"];
    const report = JSON.parse(run(0, python, plan));
    const replay = status => node(status, checker, spec, "--results", save(report), "--target", "python");
    assert.deepEqual(replay(0), { state: "examples-match", target: "python", examples: 3 });
    const [, free, absent] = sorted(report.results);
    assert.equal(free.actual, 0);
    assert.deepEqual(absent.actual, { missing: true });
    [free.actual, absent.actual] = [absent.actual, free.actual];
    assert.deepEqual(replay(4), { state: "mismatch", target: "python", failed: ["item-2", "item-3"] });
    free.actual = 0;
    assert.deepEqual(replay(4).failed, ["item-3"]);
    absent.actual = null;
    assert.equal(replay(1).state, "invalid");
    report.results = report.results.filter(row => row !== absent);
    assert.equal(replay(1).state, "invalid");
    assert.equal(run(1, python, { ...plan, cases: [...cases, { id: "invalid", inputs: { item: 4 } }] }), "");
    assert.equal(run(1, [process.execPath, "tests/contract/measure.mjs", "catalog", "blasto-native"], plan), "");

    // Different scenario names ensure silence relies on covered inputs.
    const review = read(local);
    assert.deepEqual({ ...review, covered: sorted(review.covered) }, { ...header, covered: cases, deferred: [] });
    const replies = cases.map(({ inputs }) => save({ ...header, scenario: "lookup-" + inputs.item, inputs }));
    const ask = file => node(0, "ai/propose.mjs", context, "--review", file, ...replies);
    assert.deepEqual(ask(local), []);

    // Only an incomplete copy has an open question about item 3.
    const withoutThird = rows => rows.filter(row => row.inputs.item !== 3);
    const questions = ask(save({ ...review, covered: withoutThird(review.covered) }));
    assert.equal(questions.length, 1);
    assert.deepEqual(questions[0].inputs, { item: 3 });
    const proposal = save(questions[0]);
    const partial = save({ ...brief, examples: withoutThird(examples) });
    assert.equal(node(3, checker, partial, "--proposal", proposal).state, "review-needed");
    assert.equal(node(1, checker, spec, "--proposal", proposal).state, "invalid");
    console.log("Python distinguished free and missing prices. All three covered items stayed quiet.");
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}
