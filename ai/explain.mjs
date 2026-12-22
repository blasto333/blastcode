import { read, requireThat } from "./context.mjs";
import { compare } from "./observations.mjs";
import { specLimit } from "./spec-check.mjs";
import { compareSteps } from "./steps.mjs";
import {
  checkBuild, checkConfirmations, checkReserve, checkRestaurant, checkWebsiteFolders,
  compareCart, compareRestaurant, compareTour, compareWebsite,
} from "./website-comparison.mjs";

function explain([path, ...args]) {
  if (path === "--check-website") return checkWebsiteFolders(args);
  if (path === "--compare-website") return compareWebsite(args);
  if (path === "--compare-restaurant") return compareRestaurant(args);
  if (path === "--check-restaurant") return checkRestaurant(args);
  if (path === "--check-build") return checkBuild(args);
  if (path === "--check-reserve") return checkReserve(args);
  if (path === "--check-confirmations") return checkConfirmations(args);
  if (path === "--compare-cart") return compareCart(args);
  if (path === "--compare-tour") return compareTour(args);
  const [flag, target, ...reports] = args;
  requireThat(path && flag === "--target" && target && [1, 2].includes(reports.length),
    "Usage: node ai/explain.mjs SPEC --target TARGET REPORT [SECOND_REPORT]\n" +
    "       node ai/explain.mjs --check-website FIRST_DIR SECOND_DIR\n" +
    "       node ai/explain.mjs --compare-website FIRST_DIR SECOND_DIR\n" +
    "       node ai/explain.mjs --compare-cart FIRST_DIR SECOND_DIR\n" +
    "       node ai/explain.mjs --compare-tour DIR\n" +
    "       node ai/explain.mjs --compare-restaurant FIRST_DIR SECOND_DIR --target blasto-native|blasto-wasi\n" +
    "       node ai/explain.mjs --check-restaurant DIR --target blasto-native|blasto-wasi|both\n" +
    "       node ai/explain.mjs --check-build DIR --target blasto-native|blasto-wasi|both\n" +
    "       node ai/explain.mjs --check-reserve DIR --target blasto-native|blasto-wasi|both\n" +
    "       node ai/explain.mjs --check-confirmations DIR --target blasto-native|blasto-wasi|both");
  const spec = read(path, specLimit);
  const compareReports = spec?.version === 4 ? compareSteps : compare;
  const result = compareReports(spec, target, reports);
  const title = "Examples for " + target + " · " + result.operation + " · revision " + result.revision;
  return { state: result.state, observations: [title, ...result.observations] };
}

try {
  const result = explain(process.argv.slice(2));
  console.log(result.observations.join("\n"));
  if (result.state === "invalid") process.exitCode = 1;
  if (result.state === "mismatch") process.exitCode = 4;
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
