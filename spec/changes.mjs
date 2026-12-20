import { isDeepStrictEqual } from "node:util";

function range({ min, max, unit, allowMissing }) {
  const numbers = `${min} through ${max}` + (unit ? " " + unit : "");
  if (allowMissing === undefined) return numbers;
  return numbers + (allowMissing ? " or missing" : " only");
}

function example({ inputs, expected }) {
  const pairs = Object.keys(inputs).sort().map(key => `${key}=${inputs[key]}`);
  return `(${pairs.join(", ") || "no inputs"} → ${expected.missing ? "missing" : expected})`;
}

function keys(before, after) {
  return [...new Set([...before.keys(), ...after.keys()])].sort();
}

// Both files must already be validated. Keep free-form text out of the report.
export function describeChanges(base, spec) {
  const changes = [];
  function changed(label, before, after, format = String) {
    if (!isDeepStrictEqual(before, after)) {
      changes.push(`Changed ${label} from ${format(before)} to ${format(after)}.`);
    }
  }

  for (const key of ["version", "operation", "revision"]) changed(key, base[key], spec[key]);
  if (base.purpose !== spec.purpose) changes.push("Changed purpose text.");

  const oldInputs = new Map(Object.entries(base.inputs));
  const newInputs = new Map(Object.entries(spec.inputs));
  for (const key of keys(oldInputs, newInputs)) {
    const before = oldInputs.get(key);
    const after = newInputs.get(key);
    if (!before) changes.push(`Added input ${key} (${range(after)}).`);
    else if (!after) changes.push(`Removed input ${key} (${range(before)}).`);
    else changed("input " + key, before, after, range);
  }
  changed("output", base.output, spec.output, range);

  const oldCases = new Map(base.examples.map(row => [row.id, row]));
  const newCases = new Map(spec.examples.map(row => [row.id, row]));
  for (const id of keys(oldCases, newCases)) {
    const before = oldCases.get(id);
    const after = newCases.get(id);
    if (!before) changes.push(`Added ${id} ${example(after)}.`);
    else if (!after) changes.push(`Removed ${id} ${example(before)}.`);
    else {
      if (!isDeepStrictEqual(before.expected, after.expected) || !isDeepStrictEqual(before.inputs, after.inputs)) {
        changes.push(`Changed example ${id} from ${example(before)} to ${example(after)}.`);
      }
      if (before.rule !== after.rule) changes.push(`Changed rule text for example ${id}.`);
    }
  }
  return changes;
}
