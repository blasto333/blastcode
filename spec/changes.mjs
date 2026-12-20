import { isDeepStrictEqual } from "node:util";

function range({ min, max, unit, allowMissing }) {
  const numbers = `${min} through ${max}` + (unit ? " " + unit : "");
  if (allowMissing === undefined) return numbers;
  return numbers + (allowMissing ? " or missing" : " only");
}

function example({ inputs, expected }) {
  return `(${pairs(inputs) || "no inputs"} → ${expected.missing ? "missing" : expected})`;
}

function keys(before, after) {
  return [...new Set([...before.keys(), ...after.keys()])].sort();
}

function pairs(values, format = String) {
  return Object.keys(values).sort().map(key => `${key}=${format(values[key])}`).join(", ");
}

function start(row) {
  return { initial: row.initial, expected: row.expected };
}

function step({ action, inputs, state, expected }) {
  return `${action}(${pairs(inputs)}) → ${pairs(state)}, output ${expected}`;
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

  function compareNames(label, oldValues, newValues, format) {
    const from = new Map(Object.entries(oldValues));
    const to = new Map(Object.entries(newValues));
    for (const key of keys(from, to)) {
      const name = label + " " + key;
      if (!from.has(key)) changes.push(`Added ${name} (${format(to.get(key))}).`);
      else if (!to.has(key)) changes.push(`Removed ${name} (${format(from.get(key))}).`);
      else changed(name, from.get(key), to.get(key), format);
    }
  }

  const workflow = spec.version === 4;
  if (workflow !== (base.version === 4)) {
    changes.push("Review the switch between single calls and ordered actions.");
    return changes;
  }
  if (workflow) {
    compareNames("state field", base.state, spec.state, range);
    compareNames("action", base.actions, spec.actions, inputs => pairs(inputs, range) || "no inputs");
  } else {
    compareNames("input", base.inputs, spec.inputs, range);
  }
  changed("output", base.output, spec.output, range);

  const oldCases = new Map(base.examples.map(row => [row.id, row]));
  const newCases = new Map(spec.examples.map(row => [row.id, row]));
  for (const id of keys(oldCases, newCases)) {
    const before = oldCases.get(id);
    const after = newCases.get(id);
    if (workflow) {
      if (!before || !after) {
        changes.push(`${before ? "Removed" : "Added"} scenario ${id} with ${(before ?? after).steps.length} steps.`);
        continue;
      }
      if (before.rule !== after.rule) changes.push(`Changed rule text for scenario ${id}.`);
      changed(`starting values for ${id}`, start(before), start(after),
        row => `(${pairs(row.initial)} → ${row.expected})`);
      for (let i = 0; i < Math.max(before.steps.length, after.steps.length); i++) {
        const label = `${id} step ${i + 1}`;
        if (!before.steps[i]) changes.push(`Added ${label} ${step(after.steps[i])}.`);
        else if (!after.steps[i]) changes.push(`Removed ${label} ${step(before.steps[i])}.`);
        else changed(label, before.steps[i], after.steps[i], step);
      }
      continue;
    }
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
