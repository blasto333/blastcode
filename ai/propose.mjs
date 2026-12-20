// Local preview. A model can suggest inputs, never the expected result or instructions.
import { operations, read, requireThat, validateContext } from "./context.mjs";
import { draft, review } from "./questions.mjs";

function prompt(context) {
  const signature = operations.get(context.operation);
  const { version, operation, revision } = context;
  const { purpose, inputs, output } = signature;
  return [
    "Suggest one boundary case.",
    "Return only a JSON object with version, operation, revision, scenario and inputs.",
    "Copy version, operation and revision. Use a short scenario ID matching ^[a-z][a-z0-9_-]{0,47}$.",
    "Use whole numbers for " + Object.keys(signature.inputs).join(" and ") + " within bounds. Omit answers and explanations.",
    JSON.stringify({ version, operation, revision, purpose, inputs, output }),
  ].join("\n");
}

try {
  const [path, mode, saved, ...extra] = process.argv.slice(2);
  requireThat(path && [path, saved, ...extra].every(p => p === undefined || (p && !p.startsWith("--"))) &&
    (mode === undefined || (mode === "--reply" && saved && !extra.length) ||
      (mode === "--review" && saved && extra.length >= 1 && extra.length <= 64)),
    "Usage: node ai/propose.mjs CONTEXT [--reply REPLY | --review LOCAL REPLY ...] (up to 64 replies)");
  const context = read(path);
  validateContext(context);
  if (!mode) console.log(prompt(context));
  else {
    const result = mode === "--review" ? review(context, read(saved), extra.map(file => read(file))) : draft(context, read(saved));
    console.log(JSON.stringify(result, null, 2));
  }
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
