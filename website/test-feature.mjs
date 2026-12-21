// Wait for both suites to finish, including checks after the measurements.
import { replay } from "./spec/replay.mjs";

const args = process.argv.slice(2);
if (args.length && (args.length !== 2 || args[0] !== "--save" || !args[1].trim())) {
  console.error("Usage: node website/test-feature.mjs [--save NEW_FOLDER]");
  process.exitCode = 1;
} else {
  const { greetingReport } = await import("./test-edge.mjs");
  const { cartReport } = await import("./test-demos.mjs");
  console.log(JSON.stringify(replay(cartReport, greetingReport, args[1])));
}
