// Local explanations only. These two interfaces have no question or drafting format.
import { isDeepStrictEqual } from "node:util";
import { read, requireThat } from "./context.mjs";
import { cents, describe, seats } from "./observations.mjs";
import { checkSnapshots, specLimit } from "./spec-check.mjs";

const count = { min: 1, max: 10, unit: "items" };
const items = n => n + (n === 1 ? " item" : " items");
const workflows = new Map([
  ["room.check-in.v1", {
    signature: {
      state: { guests: { min: 0, max: 5, unit: "guests" } },
      actions: { "check-in": {}, undo: {}, reset: {} },
      output: { min: 0, max: 5, unit: "seats" },
    },
    targets: ["python", "javascript", "class-page"],
    action: step => ({ "check-in": "Check in", undo: "Undo", reset: "Reset" })[step.action],
    show: ({ guests }, output) => guests + (guests === 1 ? " guest, " : " guests, ") + seats(output),
  }],
  ["cart.line.v1", {
    signature: {
      state: {
        price: { min: 0, max: 1000, unit: "cents" },
        quantity: { min: 0, max: 10, unit: "items" },
      },
      actions: { add: { count }, remove: { count }, clear: {} },
      output: { min: 0, max: 10000, unit: "cents" },
    },
    targets: ["python", "javascript"],
    action: step => step.action === "clear" ? "Clear"
      : (step.action === "add" ? "Add " : "Remove ") + items(step.inputs.count),
    show: ({ price, quantity }, output) => items(quantity) + " at " + cents(price) + " each, total " + cents(output),
  }],
]);

export function compareSteps(spec, target, paths) {
  const { operation, revision, state, actions, output } = spec;
  const workflow = workflows.get(operation);
  requireThat(workflow?.targets.includes(target) && revision === 1 &&
    isDeepStrictEqual({ state, actions, output }, workflow.signature),
    "Choose the class or cart workflow and a supported target.");

  // Spec checks the starting state and every ordered call before we index a
  // report. Scenario order may vary. Step zero is the starting display.
  const runs = paths.map(path => {
    const report = read(path, specLimit);
    const checked = checkSnapshots(spec, { report, target });
    const failed = new Set((checked.mismatches ?? []).map(({ id, step }) => id + "/" + step));
    requireThat((checked.state === "mismatch") === (failed.size > 0),
      "Check the workflow results with a compatible version of Spec.");
    return {
      rows: new Map(report.results.map(row => [row.id, row])),
      failed,
      state: checked.state,
    };
  });
  const observations = [];
  for (const example of spec.examples) {
    const { id } = example;
    for (const [i, step] of [example, ...example.steps].entries()) {
      const label = id + " step " + i + " · " + (i === 0 ? "Start" : workflow.action(step));
      const expected = workflow.show(step.initial ?? step.state, step.expected);
      observations.push(describe(label + ". The rule calls for " + expected + ". ", runs.map(run => {
        const row = run.rows.get(id);
        const observed = i === 0 ? row : row.steps[i - 1];
        return {
          value: workflow.show(observed.initial ?? observed.state, observed.actual),
          wrong: run.failed.has(id + "/" + i),
        };
      })));
    }
  }
  return { operation, revision, target, state: runs.at(-1).state, observations };
}
