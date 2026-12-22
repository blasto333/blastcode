// Run `node ai/job_019.mjs [FIRST.json SECOND.json]` with Node 24.
// Node 20.19 needs --harmony-json-parse-with-source for the shared JSON reader.
// Each file has the shape of room-addition.json. With no files, use a synthetic pair.
// Local review goes to stderr only. Exit 3 for disagreement, 0 for agreement, 1 for bad input.
import { checkId, checkInputs, exact, read, requireThat, validateContext } from "./context.mjs";
import { seats } from "./observations.mjs";

function decision(context, sheet) {
  const format = "Supply one class decision per file for the current revision.";
  exact(sheet, ["version", "operation", "baseRevision", "decisions"], format);
  const { version, operation, baseRevision, decisions } = sheet;
  requireThat(version === context.version && operation === context.operation &&
    baseRevision === context.revision && Array.isArray(decisions) && decisions.length === 1, format);
  exact(decisions[0], ["id", "guests", "seatsLeft"], format);
  const { id, guests, seatsLeft } = decisions[0];
  checkId(id);
  checkInputs(context, { guests });
  requireThat(Number.isSafeInteger(seatsLeft) && seatsLeft >= context.output.min &&
    seatsLeft <= context.output.max, "Check the number of seats left.");
  return { guests, seatsLeft };
}

try {
  const files = process.argv.slice(2);
  requireThat(files.length === 0 || files.length === 2, "Usage: node ai/job_019.mjs [FIRST.json SECOND.json]");
  const context = read(new URL("room-context.json", import.meta.url));
  validateContext(context);
  requireThat(context.operation === "room.seats.v1", "Use the class context.");

  const sheets = files.length ? files.map(path => read(path)) : [
    read(new URL("room-addition.json", import.meta.url)),
    { version: 1, operation: "room.seats.v1", baseRevision: 1,
      decisions: [{ id: "another", guests: 1, seatsLeft: 3 }] },
  ];
  const [first, second] = sheets.map(sheet => decision(context, sheet));
  // Different IDs can describe the very same arrival count.
  requireThat(first.guests === second.guests, "Compare decisions for the same number of arrivals.");
  const when = "After " + first.guests + (first.guests === 1 ? " arrival" : " arrivals");
  if (first.seatsLeft === second.seatsLeft) {
    console.error(when + ", both decisions say " + seats(first.seatsLeft) + ". No draft created.");
  } else {
    console.error(when + ", the first decision says " + seats(first.seatsLeft) +
      " and the second says " + seats(second.seatsLeft) +
      ". The teacher needs to resolve the disagreement. Original examples unchanged. No combined draft created.");
    process.exitCode = 3;
  }
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
