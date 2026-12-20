// One local owner view. No report, answer or observation reaches the question selector.
import { isDeepStrictEqual } from "node:util";
import { read, requireThat } from "./context.mjs";
import { compare } from "./observations.mjs";
import { review } from "./questions.mjs";
import { specLimit } from "./spec-check.mjs";

try {
  const [path, flag, target, report, mode, local, ...files] = process.argv.slice(2);
  requireThat(flag === "--target" && mode === "--review" && files.length >= 1 && files.length <= 64 &&
    [path, target, report, local, ...files].every(name => name && !name.startsWith("--")),
    "Usage: node ai/inspect.mjs SPEC --target TARGET REPORT --review LOCAL REPLY ...");

  const spec = read(path, specLimit);
  const result = compare(spec, target, [report]);
  const { examples, ...context } = spec;
  const coverage = read(local);
  // Validate even the replies suppressed by a mismatch. The context contains
  // only the fixed operation description, signature and version information.
  const questions = review(context, coverage, files.map(file => read(file)));
  const byId = rows => new Map(rows.map(({ id, inputs }) => [id, inputs]));
  requireThat(isDeepStrictEqual(byId(coverage.covered), byId(examples)),
    "Refresh the covered IDs and inputs from this specification before reviewing questions.");

  const mismatch = result.state === "mismatch";
  console.log(JSON.stringify({ ...result, questions: mismatch ? [] : questions }, null, 2));
  if (mismatch) process.exitCode = 4;
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
