// Wait for all selected suites to finish, including checks after the measurements.
import { replay } from "./spec/replay.mjs";

const args = process.argv.slice(2);
const includeRestaurant = args[0] === "--restaurant";
if (includeRestaurant) args.shift();
if (args.length && (args.length !== 2 || args[0] !== "--save" || !args[1].trim() || args[1].startsWith("--"))) {
  console.error("Usage: node website/test-feature.mjs [--restaurant] [--save NEW_FOLDER]");
  process.exitCode = 1;
} else {
  const { greetingReport } = await import("./test-edge.mjs");
  const { cartReport } = await import("./test-demos.mjs");
  let restaurant;
  if (includeRestaurant) {
    const { growthReports } = await import("./test-growth.mjs");
    const { tableReports } = await import("./test-steakhouse.mjs");
    restaurant = { growthReports, tableReports };
  }
  console.log(JSON.stringify(replay(cartReport, greetingReport, args[1], restaurant)));
}
