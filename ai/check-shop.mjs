// Combined checkout only. Rehearse one synthetic decision without adopting it.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const cwd = fileURLToPath(new URL("../", import.meta.url));
function run(status, ...args) {
  const result = spawnSync(process.execPath, args, { cwd, encoding: "utf8", timeout: 15000, env: {} });
  if (result.error) throw result.error;
  assert.equal(result.status, status, args.join(" ") + "\n" + result.stderr);
  return result.stdout;
}
const json = (...args) => JSON.parse(run(...args));

export function checkShop() {
  const work = mkdtempSync(join(tmpdir(), "blasto-shop-"));
  function save(name, data) {
    const file = join(work, name + ".json");
    writeFileSync(file, JSON.stringify(data), { flag: "wx" });
    return file;
  }
  try {
    const base = "spec/shop.blastospec";
    const before = readFileSync(join(cwd, base));
    const original = JSON.parse(before);
    const draft = json(0, "ai/define.mjs", "ai/context.json", "ai/shop-addition.json", "--extend", base);
    const half = { id: "half", inputs: { cents: 100, pct: 50 }, expected: 50,
      rule: "With 50% off an order of 100 cents, charge 50 cents." };
    assert.deepEqual(draft, { ...original, revision: 2, examples: [...original.examples, half] });
    const candidate = save("candidate", draft);
    const check = (status, ...args) => json(status, "spec/check.mjs", candidate, ...args);
    assert.deepEqual(check(3, "--against", base, "--plan"), { state: "review-needed" });

    // Only the temporary candidate is exercised here. Python receives no answers.
    const { examples, ...context } = draft;
    const { operation, revision, inputs, output } = context;
    const cases = examples.map(({ id, inputs }) => ({ id, inputs }));
    const plan = check(0, "--plan");
    assert.deepEqual(plan, { version: 2, operation, revision, inputs, output, cases });
    const report = JSON.parse(execFileSync("python3", ["-I", "spec/measure.py"], {
      cwd, input: JSON.stringify(plan), encoding: "utf8", timeout: 10000,
    }));
    const measured = save("measured", report);
    const results = ["--results", measured, "--target", "python"];
    assert.deepEqual(check(0, ...results), { state: "examples-match", target: "python", examples: 3 });
    assert.equal(check(3, "--against", base, ...results).state, "review-needed");
    assert.equal(json(1, "spec/check.mjs", base, ...results).state, "invalid");

    // Only the untouched Python report is measured. Simulate an overcharge in a copy.
    const copy = structuredClone(report);
    copy.results.find(row => row.id === half.id).actual = 51;
    const simulated = save("simulated-overcharge", copy);
    assert.deepEqual(check(4, "--results", simulated, "--target", "python").failed, ["half"]);
    const explain = ["ai/explain.mjs", candidate, "--target", "python"];
    assert.match(run(4, ...explain, measured, simulated), /100 cents.*50% off.*50 cents.*50 cents.*51 cents.*New mismatch/);
    assert.match(run(0, ...explain, simulated, measured), /100 cents.*50% off.*50 cents.*51 cents.*50 cents.*Now matches/);

    // Ask each open question separately using fresh suggestions for revision 2.
    const header = { version: 1, operation, revision };
    const local = save("review", { ...header, covered: cases, deferred: [] });
    for (const [scenario, cents, pct] of [["full", 500, 100], ["rounding", 101, 50]]) {
      const reply = save(scenario, { ...header, scenario, inputs: { cents, pct } });
      const inspect = (status, file) => json(status, "ai/inspect.mjs", candidate, "--target", "python",
        file, "--review", local, reply);
      assert.deepEqual(inspect(4, simulated).questions, []);
      const { questions } = inspect(0, measured);
      assert.equal(questions.length, 1);
      assert.deepEqual(questions[0].inputs, { cents, pct });
      const proposal = save(scenario + "-question", questions[0]);
      assert.deepEqual(check(3, "--proposal", proposal), { state: "review-needed", scenario, changes: [] });
    }
    assert.ok(before.equals(readFileSync(join(cwd, base))), "The shop baseline changed.");
    console.log("Python matched the shop draft. The simulated overcharge failed. Rounding and 100% off remain open.");
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}
