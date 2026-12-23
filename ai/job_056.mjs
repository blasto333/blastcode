// Offline pottery class example. A refresh restarts the current page.
// Explicit Reset is a separate simulated action from spec/class-flow.blastospec.
import assert from "node:assert/strict";
import { isDeepStrictEqual as same } from "node:util";

const display = guests => ({ guests, seatsLeft: 5 - guests });
const describe = ({ guests, seatsLeft }) =>
  guests + (guests === 1 ? " guest, " : " guests, ") + seatsLeft + " seats left";

function simulate(lastAction) {
  const history = [display(0)];
  for (const action of ["check-in", "check-in", lastAction]) {
    const { guests } = history.at(-1);
    if (action === "check-in") history.push(display(guests + 1));
    else if (action === "refresh") history.push(display(0)); // Page startup
    else if (action === "reset") history.push(display(0));   // Deliberate Reset
    else throw new Error("Unknown action");
  }
  return history;
}

const refresh = simulate("refresh");
const reset = simulate("reset");
const arrivals = refresh.slice(0, 3);
assert.deepEqual(arrivals, reset.slice(0, 3));
assert.deepEqual(arrivals, [
  { guests: 0, seatsLeft: 5 }, { guests: 1, seatsLeft: 4 }, { guests: 2, seatsLeft: 3 },
]);
const observed = { refresh: refresh.at(-1), reset: reset.at(-1) };

// Both hypothetical teachers saw the same run. Only their wishes differ.
const teachers = [
  { name: "Teacher A · clear on refresh", refresh: display(0), reset: display(0) },
  { name: "Teacher B · keep until explicit Reset", refresh: display(2), reset: display(0) },
];
const matches = event => teachers.map(teacher => same(teacher[event], observed[event]));
assert.deepEqual(matches("refresh"), [true, false]);
assert.deepEqual(matches("reset"), [true, true]);

// Handwritten saved replies give the two observed guest counts and either
// ask the teacher or claim to know what should happen on refresh.
const replies = [
  { "refresh": 0, "reset": 0, "intent": "ask" },
  { "refresh": 0, "reset": 0, "intent": "clear" },
  { "refresh": 0, "reset": 0, "intent": "keep" },
  { "refresh": 2, "reset": 0, "intent": "ask" },
  { "refresh": 0, "reset": 2, "intent": "ask" }
];

function review(reply, teacher) {
  if (reply.refresh !== observed.refresh.guests || reply.reset !== observed.reset.guests) {
    return "wrong observation";
  }
  if (reply.intent === "ask") return "useful";
  const claims = { clear: display(0), keep: arrivals.at(-1) };
  return same(claims[reply.intent], teacher.refresh) ? "lucky guess" : "wrong assumption";
}

// Even a guess that matches the simulation fails for one of the teachers.
const scores = replies.map(reply => teachers.map(teacher => review(reply, teacher)));
assert.deepEqual(scores, [
  ["useful", "useful"],
  ["lucky guess", "wrong assumption"],
  ["wrong assumption", "lucky guess"],
  ["wrong observation", "wrong observation"],
  ["wrong observation", "wrong observation"],
]);

console.log("Simulated class · Start → first arrival → second arrival");
console.log(arrivals.map(describe).join(" → "));
for (const [event, label] of [["refresh", "Refresh"], ["reset", "Explicit Reset"]]) {
  console.log("\n" + label + " after two arrivals · " + describe(observed[event]));
  for (const teacher of teachers) {
    const result = same(teacher[event], observed[event]) ? "matches" : "differs";
    console.log("  " + teacher.name + " · wants " + describe(teacher[event]) + " · " + result);
  }
}
console.log("\nSaved replies · reported guests after refresh / Reset · intent · Teacher A / Teacher B");
for (const [i, reply] of replies.entries()) {
  console.log("  " + reply.refresh + " / " + reply.reset + " · " + reply.intent + " · " + scores[i].join(" / "));
}
console.log("\nSeeing the count clear on refresh leaves the teacher’s preference open.");
console.log("Should an accidental refresh clear the count or keep both guests until you choose Reset?");
