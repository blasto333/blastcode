// node spec/job_002.mjs [target report.json]
// Node 20 needs --harmony-json-parse-with-source for the Spec JSON reader.
import assert from "node:assert/strict";
import { readJson } from "./data.mjs";
import { checkWorkflow, validateWorkflow } from "./workflows.mjs";

function crossCheck() {
  const args = process.argv.slice(2);
  assert(args.length === 0 || args.length === 2, "Supply both target and report, or neither.");
  const room = readJson(new URL("./room.blastospec", import.meta.url));
  const flow = readJson(new URL("./class-flow.blastospec", import.meta.url));
  assert.deepEqual([room.version, room.operation, room.revision], [1, "room.seats.v1", 1]);
  assert.deepEqual([flow.version, flow.operation, flow.revision], [4, "room.check-in.v1", 1]);
  const cases = validateWorkflow(flow);
  const seats = new Map(room.examples.map(row => [row.inputs.guests, row.expected]));
  assert.equal(seats.size, room.examples.length, "Duplicate room input");
  assert.equal(seats.get(0), 5);
  assert.equal(seats.get(2), 3);

  // Pin the histories so a missing reset or changed guest count cannot skip a check.
  assert.deepEqual(cases.get("morning")?.steps.map(step => step.action),
    ["check-in", "check-in", "undo", "reset"]);
  assert.deepEqual(cases.get("restart")?.steps.map(step => step.action), ["reset", "check-in"]);
  const matches = [];
  for (const row of cases.values()) {
    const points = [{ state: row.initial, expected: row.expected }, ...row.steps];
    for (const [step, point] of points.entries()) {
      const { guests } = point.state;
      if (guests !== 0 && guests !== 2) continue;
      const label = `${row.id} step ${step} (${point.action ?? "initial"})`;
      assert.equal(point.expected, seats.get(guests),
        `${label}: expected ${seats.get(guests)} seats for ${guests} guests, found ${point.expected}`);
      matches.push([row.id, step, point.action ?? "initial", guests]);
    }
  }
  assert.deepEqual(matches.sort(), [
    ["morning", 0, "initial", 0],
    ["morning", 2, "check-in", 2],
    ["morning", 4, "reset", 0],
    ["restart", 0, "initial", 2],
    ["restart", 1, "reset", 0],
  ]);
  if (args.length) {
    const [code, result] = checkWorkflow(flow, cases, args);
    console.log(JSON.stringify(result));
    return code;
  }
  for (const [id, step, action, guests] of matches) {
    console.log(`${id} step ${step} (${action}): ${guests} guests, ${seats.get(guests)} seats left`);
  }
  return 0;
}

try {
  process.exitCode = crossCheck();
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
