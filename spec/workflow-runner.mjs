// Two local programs. Only the plan's starting state and actions reach them.
import { isDeepStrictEqual } from "node:util";
import { readJson } from "./data.mjs";
import { validatePlan } from "./workflows.mjs";

const capacity = 5;
const itemLimit = 10;

function startClass({ guests }) {
  return {
    read() {
      return { state: { guests }, actual: capacity - guests };
    },
    apply(action) {
      if (action === "check-in" && guests < capacity) guests++;
      else if (action === "undo" && guests > 0) guests--;
      else if (action === "reset") guests = 0;
      else throw new Error("Invalid check-in action.");
    },
  };
}

function startCart({ price, quantity }) {
  return {
    read() {
      return { state: { price, quantity }, actual: price * quantity };
    },
    apply(action, { count }) {
      if (action === "add" && quantity + count <= itemLimit) quantity += count;
      else if (action === "remove" && count <= quantity) quantity -= count;
      else if (action === "clear") quantity = 0;
      else throw new Error("Invalid cart action.");
    },
  };
}

// The runner declares its own interfaces. Plans cannot change the limits.
const count = { min: 1, max: itemLimit, unit: "items" };
const room = {
  version: 4, operation: "room.check-in.v1", revision: 1,
  state: { guests: { min: 0, max: capacity, unit: "guests" } },
  actions: { "check-in": {}, undo: {}, reset: {} },
  output: { min: 0, max: capacity, unit: "seats" },
};
const cart = {
  version: 4, operation: "cart.line.v1", revision: 1,
  state: {
    price: { min: 0, max: 1000, unit: "cents" },
    quantity: { min: 0, max: itemLimit, unit: "items" },
  },
  actions: { add: { count }, remove: { count }, clear: {} },
  output: { min: 0, max: 10000, unit: "cents" },
};

function measure({ cases, ...header }, signature, start) {
  if (!isDeepStrictEqual(header, signature)) throw new Error("Unsupported interface.");
  const results = cases.map(row => {
    const program = start(row.initial);
    const { state: initial, actual } = program.read();
    const steps = row.steps.map(({ action, inputs }) => {
      program.apply(action, inputs);
      return { action, inputs, ...program.read() };
    });
    return { id: row.id, initial, actual, steps };
  });
  return { ...signature, target: "javascript", results };
}

try {
  const [file, ...extra] = process.argv.slice(2);
  if (!file || file.startsWith("--") || extra.length) throw new Error("Expected one plan.");
  const plan = readJson(file);
  validatePlan(plan);
  const report = plan.operation === room.operation
    ? measure(plan, room, startClass)
    : measure(plan, cart, startCart);
  console.log(JSON.stringify(report));
} catch {
  console.error("Supply one valid plan for the class or cart. Check the starting state and each action.");
  process.exitCode = 1;
}
