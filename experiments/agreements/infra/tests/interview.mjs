import assert from "node:assert/strict";
import { interview } from "../interview.mjs";
import { questionsFor } from "../spec.mjs";

const ticket = { method: "GET", path: "/total", field: "total", result: "u16",
  params: [{ name: "price", max: 65535 }, { name: "quantity", max: 9 }] };
const welcome = { method: "GET", path: "/", field: "message", result: "string", params: [] };
const routes = [ticket, welcome];
const blank = { name: "tickets", goal: "Calculate ticket totals.", needs: ["http"] };

async function run(spec, answers, list = routes) {
  const prompts = [];
  const before = structuredClone(spec);
  try {
    const saved = await interview(spec, list, async prompt => {
      prompts.push(prompt);
      return answers.shift();
    });
    assert.deepEqual(answers, []);
    return { saved, prompts };
  } finally {
    assert.deepEqual(spec, before);
  }
}

const { saved } = await run(blank, ["Multiply by the number of tickets.", "5", "3", "15", "Welcome visitors.", "Hello!"]);
assert.deepEqual(saved.promises, [
  { rule: "Multiply by the number of tickets.", path: "/total", inputs: { price: 5, quantity: 3 }, expected: 15 },
  { rule: "Welcome visitors.", path: "/", inputs: {}, expected: "Hello!" },
]);
assert.deepEqual(questionsFor(saved, routes), []);

const open = {
  ...saved, questions: ["Can tickets be free?", "Are refunds allowed?"],
  decisions: [{ question: "How many tickets?", answer: "Nine, the row size." }],
  secrets: ["HIDDEN_TOKEN"],
};
const { saved: more, prompts } = await run(open, [
  " Yes, for guests. ", "defer", "A guest pays nothing.", "0", "3", "0", "",
]);
assert.deepEqual(more.questions, [open.questions[1]]);
assert.deepEqual(more.decisions, [...open.decisions, { question: open.questions[0], answer: "Yes, for guests." }]);
assert.deepEqual(more.promises.slice(0, 2), open.promises);
assert.equal(more.promises[2].expected, 0);
assert.match(prompts[2], /Multiply by the number of tickets/);
assert.match(prompts[2], /price=5, quantity=3 → 15/);
assert.match(prompts[2], /quantity 0[.][.]9.*total u16/);
await assert.rejects(run(saved, ["Check free tickets", ""]), /incomplete/);
await assert.rejects(run({ ...blank, suggestions: [saved.promises[0]] }, ["No, this is wrong"]), /accept, reject/);
assert.ok(!prompts.join("\n").includes("HIDDEN_TOKEN"));
assert.deepEqual((await run(open, ["", "  ", "Defer", ""])).saved, open);

for (const skipped of [[""], ["Rule", ""], ["Rule", "4", "defer"], ["Rule", "4", "1", ""]]) {
  const { saved: partial } = await run(blank, [...skipped, ""]);
  assert.deepEqual(questionsFor(partial, routes), questionsFor(blank, routes));
  assert.deepEqual(partial, blank);
}
for (const value of ["", "defer", "   quoted   "]) {
  const { saved: quoted } = await run(blank, ["Display this text.", JSON.stringify(value)], [welcome]);
  assert.equal(quoted.promises[0].expected, value);
}
await assert.rejects(run(blank, ["Rule", "1"]), /interrupted/);
await assert.rejects(run(saved, ["Changed amount", "5", "3", "14"]), /uplicate|ontradict/);
await assert.rejects(run(open, ["x".repeat(241)]));
await assert.rejects(run(blank, ["Hi", '"oops'], [welcome]), /quoted/);
for (const wrong of ["-1", "+1", "1e3", "1.1", "10", "01", "0x1", "4294967296"]) {
  await assert.rejects(run(blank, ["A rule", "5", wrong]), /whole number/);
}
await assert.rejects(run(blank, ["A rule", "5", "3", "65536"]), /whole number/);
console.log("Interview passed. Human decisions, existing examples, deferrals and bounds checked.");
