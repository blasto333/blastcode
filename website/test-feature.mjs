// Wait for all selected suites to finish, including checks after the measurements.
import { replay } from "./spec/replay.mjs";

const args = process.argv.slice(2);
const mode = ["--restaurant", "--tour"].includes(args[0]) ? args.shift() : undefined;
if (args.length && (args.length !== 2 || args[0] !== "--save" || !args[1].trim() || args[1].startsWith("--"))) {
  console.error("Usage: node website/test-feature.mjs [--restaurant | --tour] [--save NEW_FOLDER]");
  process.exitCode = 1;
} else {
  const { greetingReport } = await import("./test-edge.mjs");
  const { cartReport } = await import("./test-demos.mjs");
  let extra;
  if (mode === "--restaurant") {
    const { growthReports } = await import("./test-growth.mjs");
    const { tableReports } = await import("./test-steakhouse.mjs");
    extra = { growthReports, tableReports };
  } else if (mode === "--tour") {
    const { tourReports } = await import("./test-tour.mjs");
    extra = { tourReports };
  }
  console.log(JSON.stringify(replay(cartReport, greetingReport, args[1], extra)));
}
