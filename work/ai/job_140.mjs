// Offline example for Node 24. The AI reviewer suggests one question at a time.
// This leaderboard is synthetic. Names here are valid lowercase scenario IDs.
// Use its shop priorities as points so we can exercise the real tie breaker
// without adding a leaderboard operation or changing any owner decisions.
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";
import { operations, read, validateContext } from "./context.mjs";
import { review } from "./questions.mjs";

const sample = name => read(new URL(name, import.meta.url));
const context = sample("context.json");
validateContext(context);
const local = sample("review.json");
const full = sample("reply.json");
const discount = cents => ({ ...full, inputs: { ...full.inputs, cents } });
const players = [
  { id: "p1", score: 3, reply: full },
  { id: "p2", score: 3, reply: discount(501) },
  { id: "p3", score: 3, reply: discount(502) },
  { id: "p0", score: 2, reply: sample("rounding-reply.json") },
];
for (const player of players) {
  assert.equal(operations.get(context.operation).priority(player.reply.inputs), player.score);
}

function permutations(rows) {
  if (!rows.length) return [[]];
  return rows.flatMap((row, i) =>
    permutations(rows.filter((_, j) => i !== j)).map(rest => [row, ...rest]));
}

// Remove each pick from this batch only. Track identity by the fixed inputs,
// so changing a label alone never counts as moving a player.
function suggest(rows, key) {
  const left = [...rows];
  const order = [];
  while (left.length) {
    const replies = left.map(player => ({ ...player.reply, scenario: player[key] }));
    const [pick] = review(context, local, replies);
    const index = left.findIndex(player => isDeepStrictEqual(player.reply.inputs, pick.inputs));
    assert.notEqual(index, -1);
    order.push(left.splice(index, 1)[0].id);
  }
  return order;
}

// Handwritten predictions for name order. Permute the names of p1, p2, p3,
// then change only p3's name, once across the tie and once within its place.
// p0 ("amy") sorts first by either key but must finish last on points.
const trials = [
  [["bea", "kai", "zoe"], ["p1", "p2", "p3"]],
  [["bea", "zoe", "kai"], ["p1", "p3", "p2"]],
  [["kai", "bea", "zoe"], ["p2", "p1", "p3"]],
  [["kai", "zoe", "bea"], ["p3", "p1", "p2"]],
  [["zoe", "bea", "kai"], ["p2", "p3", "p1"]],
  [["zoe", "kai", "bea"], ["p3", "p2", "p1"]],
  [["bea", "kai", "ava"], ["p3", "p1", "p2"]],
  [["bea", "kai", "uma"], ["p1", "p2", "p3"]],
];
const byId = ["p1", "p2", "p3", "p0"];
const results = trials.map(([names, tied]) => {
  const board = players.map((player, i) => ({ ...player, name: names[i] ?? "amy" }));
  const batches = permutations(board);
  assert.equal(new Set(batches.map(rows => rows.map(player => player.id).join())).size, 24);
  for (const rows of batches) {
    assert.deepEqual(suggest(rows, "name"), [...tied, "p0"]);
    assert.deepEqual(suggest(rows, "id"), byId);
  }
  return {
    "Names of p1 p2 p3": names.join(" "),
    "Name as scenario": [...tied, "p0"].join(" "),
    "ID as scenario": byId.join(" "),
  };
});

// Shared display names are legitimate. Using one scenario for distinct
// inputs is a mistake and must reject the batch, even after a valid reply.
const shared = players.map((player, i) => ({ ...player, name: ["bea", "sam", "sam", "amy"][i] }));
assert.throws(() => suggest(shared, "name"), /different inputs/);
assert.deepEqual(suggest(shared, "id"), byId);

console.table(results);
console.log("All 24 input orders agree for each row. The top three scores stay tied.");
console.log("Alphabetical ties are easy to scan. Renaming zoe to ava moves p3 from third to first.");
console.log("Unique IDs tolerate shared names and keep places stable, but their order can look arbitrary.");
console.log("Which display order does the owner want for a tie?");
