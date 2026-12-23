// Local example. Run node ai/job_026.mjs with Node 24.
// On Node 20 use node --harmony-json-parse-with-source ai/job_026.mjs.
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { read } from "./context.mjs";
import { cents, describe } from "./observations.mjs";
import { checkWorkflow, validateWorkflow } from "../spec/workflows.mjs";

// Handwritten observations. The next addition restores the price, so even
// checking every total and the final state would miss the mistake.
const history = {
  "id": "mugs", "initial": { "price": 500, "quantity": 0 }, "actual": 0,
  "steps": [
    { "action": "add", "inputs": { "count": 3 }, "state": { "price": 500, "quantity": 3 }, "actual": 1500 },
    { "action": "remove", "inputs": { "count": 1 }, "state": { "price": 500, "quantity": 2 }, "actual": 1000 },
    { "action": "clear", "inputs": {}, "state": { "price": 0, "quantity": 0 }, "actual": 0 },
    { "action": "add", "inputs": { "count": 1 }, "state": { "price": 500, "quantity": 1 }, "actual": 500 }
  ]
};

// Saved replies name the first differing field. Null claims all steps match.
const replies = [
  { "step": 3, "field": "price" },
  { "step": 3, "field": "quantity" },
  { "step": 3, "field": "total" },
  { "step": 4, "field": "price" },
  null
];

const { examples, purpose, ...signature } = read(new URL("../spec/cart-flow.blastospec", import.meta.url));
const mugs = examples.find(row => row.id === "mugs");
// Extend only this synthetic example. The saved rule ends at Clear.
const nextAdd = {
  "action": "add", "inputs": { "count": 1 }, "state": { "price": 500, "quantity": 1 }, "expected": 500
};
const extended = { ...mugs, steps: [...mugs.steps, nextAdd] };

function check(dir, name, example, result) {
  const spec = { ...signature, purpose, examples: [example] };
  const file = join(dir, name + ".json");
  const report = { ...signature, target: "python", results: [result] };
  writeFileSync(file, JSON.stringify(report), { flag: "wx", mode: 0o600 });
  const [, checked] = checkWorkflow(spec, validateWorkflow(spec), ["python", file]);
  return checked.mismatches ?? [];
}

function supports([first], reply) {
  if (!first) return reply === null;
  const { step, expected, actual } = first;
  const value = (row, field) => field === "total" ? row.output : row.state[field];
  return ["price", "quantity", "total"].some(field =>
    isDeepStrictEqual(reply, { step, field }) && value(expected, field) !== value(actual, field));
}

function show({ initial, state, expected, actual }) {
  const { price, quantity } = initial ?? state;
  return quantity + (quantity === 1 ? " item" : " items") + " at " + cents(price) +
    " each, total " + cents(expected ?? actual);
}

const scratch = fileURLToPath(new URL("../.scratch/", import.meta.url));
mkdirSync(scratch, { recursive: true });
const dir = mkdtempSync(join(scratch, "job-026-"));
try {
  const prefix = { ...history, steps: history.steps.slice(0, mugs.steps.length) };
  const corrected = structuredClone(history);
  corrected.steps.find(step => step.action === "clear").state.price = mugs.initial.price;
  const throughClear = check(dir, "clear", mugs, prefix);
  const throughAdd = check(dir, "add", extended, history);
  const control = check(dir, "corrected", extended, corrected);

  console.log("Synthetic mug history · " + signature.operation + " · revision " + signature.revision);
  console.log("The saved example ends at Clear. The next Add is hypothetical.");
  const observed = [history, ...history.steps];
  for (const [step, rule] of [extended, ...extended.steps].entries()) {
    const action = step === 0 ? "Start" : rule.action === "clear" ? "Clear"
      : (rule.action === "add" ? "Add " : "Remove ") + rule.inputs.count;
    const label = mugs.id + " step " + step + " · " + action + ". The rule calls for " + show(rule) + ". ";
    const wrong = throughAdd.some(diff => diff.step === step);
    console.log(describe(label, [{ value: show(observed[step]), wrong }]));
  }

  if (throughAdd.every(({ expected, actual }) => expected.output === actual.output)) {
    console.log("Every total matches. With zero items, any unit price gives a total of zero.");
  }
  console.log("\nWhich saved reply identifies the first difference?");
  const verdict = (differences, reply) => supports(differences, reply) ? "Supported" : "Mistaken";
  console.table(replies.map(reply => ({
    "Saved reply": reply ? "Step " + reply.step + " " + reply.field : "All steps match",
    "Through Clear": verdict(throughClear, reply),
    "After Add": verdict(throughAdd, reply),
    "Corrected": verdict(control, reply),
  })));
} finally {
  rmSync(dir, { recursive: true, force: true });
}
