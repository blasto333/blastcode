import { read, requireThat } from "./context.mjs";
import { compare } from "./observations.mjs";
import { specLimit } from "./spec-check.mjs";
import { compareSteps } from "./steps.mjs";

try {
  const [path, flag, target, ...reports] = process.argv.slice(2);
  requireThat(path && flag === "--target" && target && [1, 2].includes(reports.length),
    "Usage: node ai/explain.mjs SPEC --target TARGET REPORT [SECOND_REPORT]");
  const spec = read(path, specLimit);
  const explain = spec?.version === 4 ? compareSteps : compare;
  const result = explain(spec, target, reports);
  const title = "Examples for " + target + " · " + result.operation + " · revision " + result.revision;
  console.log([title, ...result.observations].join("\n"));
  if (result.state === "mismatch") process.exitCode = 4;
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
