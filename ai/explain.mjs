// Local owner view only. Neither a prompt nor an input to the draft command.
import { read, requireThat, validateContext } from "./context.mjs";
import { checkSnapshots, specLimit } from "./spec-check.mjs";

const cents = n => n + (n === 1 ? " cent" : " cents");
const situations = {
  "room.seats.v1": {
    when: ({ guests }) => "After " + guests + (guests === 1 ? " arrival" : " arrivals"),
    show: n => n + (n === 1 ? " seat left" : " seats left"),
  },
  "shop.price.v1": {
    when: input => "For an order of " + cents(input.cents) + " with " + input.pct + "% off",
    show: cents,
  },
  "catalog.price.v1": {
    when: ({ item }) => "For item " + item,
    show: price => price.missing ? "no known price" : cents(price),
  },
};

function compare(spec, target, paths) {
  const { examples, ...context } = spec ?? {};
  validateContext(context);
  const { when, show } = situations[context.operation];
  const targets = ["python", "blasto-native", "blasto-wasi", "blasto-worker", "blasto-browser"];
  requireThat(targets.includes(target), "Choose a supported target independently of the reports.");

  // Spec checks every ID and argument, the target and all limits before any
  // observation is displayed. Neither report can supply the expected answers.
  const runs = paths.map(path => {
    const report = read(path, specLimit);
    const checked = checkSnapshots(spec, { report, target });
    return {
      failed: new Set(checked.failed),
      actual: new Map(report.results.map(row => [row.id, row.actual])),
    };
  });
  const [first, second] = runs;
  const lines = ["Examples for " + target + " · revision " + context.revision];
  for (const { id, inputs, expected } of examples) {
    const start = when(inputs) + ", the rule calls for " + show(expected) + ". ";
    const value = show(first.actual.get(id));
    const wasWrong = first.failed.has(id);
    if (!second) {
      lines.push(start + "The report shows " + value + ". " + (wasWrong ? "Mismatch." : "Match."));
      continue;
    }
    const nowWrong = second.failed.has(id);
    const change = wasWrong ? (nowWrong ? "Still differs." : "Now matches.")
      : (nowWrong ? "New mismatch." : "Both match.");
    lines.push(start + "First report showed " + value + ". Second report showed " +
      show(second.actual.get(id)) + ". " + change);
  }
  console.log(lines.join("\n"));
  if (runs.at(-1).failed.size) process.exitCode = 4;
}

try {
  const [path, flag, target, ...reports] = process.argv.slice(2);
  requireThat(path && flag === "--target" && target && [1, 2].includes(reports.length),
    "Usage: node ai/explain.mjs SPEC --target TARGET REPORT [SECOND_REPORT]");
  compare(read(path, specLimit), target, reports);
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
