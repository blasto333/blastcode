// Combined checkout only. Measure fresh workflows before simulating mistakes.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const cwd = fileURLToPath(new URL("../", import.meta.url));
const work = mkdtempSync(join(tmpdir(), "blasto-steps-"));
const secret = "PRIVATE_OWNER_NOTE";
let next = 0;
function save(data) {
  const path = join(work, ++next + ".json");
  writeFileSync(path, JSON.stringify(data), { flag: "wx" });
  return path;
}

function run(status, [bin, ...args], input) {
  const result = spawnSync(bin, args, {
    cwd, input: JSON.stringify(input), encoding: "utf8", timeout: 15000, env: { PATH: process.env.PATH },
  });
  if (result.error) throw result.error;
  assert.ok(!(result.stdout + result.stderr).includes(secret));
  assert.equal(result.status, status, args.join(" ") + "\n" + result.stderr);
  if (status === 1) {
    assert.equal(result.stdout, "");
    assert.ok(result.stderr.trim());
  } else {
    assert.equal(result.stderr, "");
    assert.ok(result.stdout.trim());
  }
  return result.stdout;
}

const python = plan => JSON.parse(run(0, ["python3", "-I", "spec/measure.py"], plan));
const row = (rows, id) => rows.find(item => item.id === id);
function measure(app) {
  const spec = JSON.parse(readFileSync(join(cwd, "spec", app + "-flow.blastospec")));
  spec.examples[0].rule = secret;
  const path = save(spec);
  const plan = JSON.parse(run(0, [process.execPath, "spec/check.mjs", path, "--plan"]));
  const py = python(plan);
  const js = JSON.parse(run(0, [process.execPath, "spec/workflow-runner.mjs", save(plan)]));
  function explain(status, target, ...reports) {
    return run(status, [process.execPath, "ai/explain.mjs", path, "--target", target, ...reports.map(save)]);
  }
  for (const [target, report] of [["python", py], ["javascript", js]]) {
    const lines = explain(0, target, report);
    assert.ok(lines.startsWith("Examples for " + target + " · " + spec.operation + " · revision 1\n"));
    for (const { id, steps } of plan.cases) {
      for (let i = 0; i <= steps.length; i++) assert.match(lines, new RegExp(id + " step " + i + ".*Match\\."));
    }
  }
  // These pairs agree with each other, but the assistant only knows the
  // reviewed units, actions and limits of the original examples.
  const field = app === "class" ? "guests" : "quantity";
  for (const change of [
    { state: { ...spec.state, [field]: { ...spec.state[field], max: 20 } } },
    { actions: { ...spec.actions, skip: {} } },
    { output: { ...spec.output, unit: "points" } },
  ]) {
    const altered = save({ ...spec, ...change });
    const report = save({ ...py, ...change });
    run(0, [process.execPath, "spec/check.mjs", altered, "--results", report, "--target", "python"]);
    run(1, [process.execPath, "ai/explain.mjs", altered, "--target", "python", report]);
  }
  return { plan, py, js, explain };
}

try {
  const room = measure("class");
  const { py, js, explain } = room;
  const missed = structuredClone(py);
  missed.results.reverse();
  Object.assign(row(missed.results, "morning").steps[2], { state: { guests: 2 }, actual: 3 });
  const lines = explain(4, "python", missed);
  assert.match(lines, /restart step 0.*Start.*2 guests.*3 seats left.*Match\./);
  assert.match(lines, /morning step 1.*Check in.*1 guest.*4 seats left.*Match\./);
  assert.match(lines, /morning step 2.*Check in.*2 guests.*3 seats left.*Match\./);
  assert.match(lines, /morning step 3.*Undo.*1 guest.*4 seats left.*2 guests.*3 seats left.*Mismatch\./);
  assert.match(lines, /morning step 4.*Reset.*0 guests.*5 seats left.*Match\./);
  const fixed = explain(0, "python", missed, py);
  assert.match(fixed, /morning step 3.*2 guests.*1 guest.*Now matches\./);
  assert.match(fixed, /morning step 4.*Both match\./);
  assert.match(explain(4, "python", py, missed), /morning step 3.*New mismatch\./);
  assert.match(explain(4, "python", missed, missed), /morning step 3.*Still differs\./);
  const start = structuredClone(js);
  row(start.results, "restart").actual = 5;
  assert.match(explain(4, "javascript", start), /restart step 0.*3 seats left.*5 seats left.*Mismatch\./);

  // Both alternate plans are executable and end at the same display.
  const stale = structuredClone(room.plan);
  row(stale.cases, "restart").initial.guests = 1;
  explain(1, "python", python(stale));
  const steps = row(room.plan.cases, "morning").steps;
  [steps[1], steps[2]] = [steps[2], steps[1]];
  explain(1, "python", py, python(room.plan));
  explain(1, "python", py, js);
  explain(1, "sqlite", { ...py, target: "sqlite" });
  explain(1, "python", { ...py, revision: 2 });
  explain(1, "python", py, { ...py, note: secret });

  const cart = measure("cart");
  const lost = structuredClone(cart.js);
  row(lost.results, "samples").steps[0].state.quantity = 1;
  const bill = cart.explain(4, "javascript", lost);
  assert.match(bill, /mugs step 2.*Remove 1 item.*2 items.*1000 cents.*Match\./);
  assert.match(bill, /mugs step 3.*Clear.*0 items.*0 cents.*Match\./);
  assert.match(bill, /samples step 1.*Add 2 items.*3 items.*total 0 cents.*1 item.*total 0 cents.*Mismatch\./);
  assert.match(bill, /samples step 2.*Remove 3 items.*0 items.*0 cents.*Match\./);
  cart.explain(1, "class-page", { ...cart.js, target: "class-page" });
  row(cart.plan.cases, "samples").steps[0].inputs.count = 3;
  cart.explain(1, "python", python(cart.plan));
  console.log("Checked class and cart steps on Python and JavaScript, including Undo and free samples.");
} finally {
  rmSync(work, { recursive: true, force: true });
}
