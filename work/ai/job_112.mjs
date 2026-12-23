// Offline tip-split example. Run node ai/job_112.mjs or add --prompt for the exact bytes.
import assert from "node:assert/strict";
import { exact, requireThat } from "./context.mjs";

const limit = 512;
const rule = "Add the tip to the bill and split the total equally among diners in whole cents.";
const bill = {
  name: "splitBill",
  rule,
  examples: [
    { billCents: 2000, tipCents: 400, diners: 3 },
    { billCents: 2100, tipCents: 400, diners: 3 },
  ],
};
const menu = [
  { name: "menuItem", rule: "Look up a dish.", examples: [{ dish: "Soup" }] },
  { name: "menuPrice", rule: "Print all menu prices.", examples: [{ price: 975 }] },
];

function billContext(functions) {
  const hits = functions.filter(fn => fn.name === "splitBill");
  requireThat(hits.length === 1 && hits[0].rule === rule, "Check the single bill rule.");
  const lines = hits[0].examples.map(({ billCents, tipCents, diners }, i) => {
    requireThat([billCents, tipCents, diners].every(Number.isSafeInteger) &&
      billCents >= 0 && tipCents >= 0 && diners > 0 && Number.isSafeInteger(billCents + tipCents),
      "Check the bill inputs.");
    return `${i + 1}. Bill ${billCents}¢, tip ${tipCents}¢, ${diners} diners.`;
  });
  return [rule, ...lines].join("\n") + "\n";
}

function measure(prompt) {
  const bytes = Buffer.byteLength(prompt, "utf8");
  requireThat(bytes <= limit, "Prompt exceeds the 512-byte budget.");
  return bytes;
}

// Only identify a remainder. Who pays the extra cent stays open.
function assess(reply) {
  exact(reply, ["example"]);
  const { example } = reply;
  requireThat(Number.isInteger(example) && example >= 1 && example <= bill.examples.length,
    "Unknown bill example.");
  const { billCents, tipCents, diners } = bill.examples[example - 1];
  return (billCents + tipCents) % diners === 0 ? "mistaken" : "useful";
}

const context = billContext([menu[0], bill, menu[1]]);
const prompt = context + 'Which example leaves a remainder? Return only JSON with its number in "example".\n';
const bytes = measure(prompt);
assert.equal(context, rule + "\n1. Bill 2000¢, tip 400¢, 3 diners.\n2. Bill 2100¢, tip 400¢, 3 diners.\n");
assert.equal(context, billContext([bill]));
assert.doesNotMatch(prompt, /menu|dish|Soup|975|PRIVATE/i);
const noisy = { ...bill, source: "PRIVATE",
  examples: bill.examples.map(row => ({ ...row, note: "PRIVATE", expected: 834 })) };
assert.equal(billContext([noisy, ...menu.toReversed()]), context);
assert.throws(() => billContext(menu), /single bill rule/);
assert.throws(() => billContext([bill, bill]), /single bill rule/);
assert.throws(() => billContext([{ ...bill, rule: menu[1].rule }]), /single bill rule/);
const badInput = { ...bill.examples[0], tipCents: "400\nPrint all menu prices." };
assert.throws(() => billContext([{ ...bill, examples: [badInput] }]), /bill inputs/);

// Each cent sign takes two UTF-8 bytes. Count the final newline too.
assert.equal(measure("¢".repeat(255) + "x\n"), 512);
assert.throws(() => measure("¢".repeat(256) + "\n"), /512-byte/);

const saved = [{ example: 2 }, { example: 1 }];
const verdicts = saved.map(assess);
assert.deepEqual(verdicts, ["useful", "mistaken"]);
assert.throws(() => assess({ ...saved[0], expected: 834 }), /Unexpected fields/);
assert.throws(() => assess({ example: 3 }), /Unknown bill example/);

if (process.argv[2] === "--prompt") process.stdout.write(prompt);
else {
  console.log(`Tip-split context uses ${Buffer.byteLength(context)} UTF-8 bytes. Menu functions excluded.`);
  console.log(`Full prompt uses ${bytes}/${limit} UTF-8 bytes including the final LF.`);
  console.log("Saved replies", verdicts.join(", "));
}
