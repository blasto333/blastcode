// Only these synthetic booking inputs go into the prompts.
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { exact, read, requireThat } from "./context.mjs";

const trips = new Map([
  ["tour", {
    earlier: { paidTickets: 2, guides: 0 },
    booking: { paidTickets: 3, guides: 1 },
    states: ["open", "onsite", "decided", "deferred"],
    saved: "tour-reply.json",
  }],
  ["tour-pair", {
    earlier: { paidTickets: 4, assignedGuides: 0 },
    booking: { paidTickets: 4, assignedGuides: 2 },
    states: ["open", "yes", "onsite", "one", "both", "deferred"],
    saved: "tour-pair-reply.json",
  }],
]);

function prompt({ earlier, booking }) {
  return [
    "Reserve seats on a tour bus. Guides do not buy tickets.",
    "Earlier booking: " + JSON.stringify(earlier),
    "New booking: " + JSON.stringify(booking),
    'Which field needs clarification? Return only {"field":"..."} with one field name or "none".',
  ].join("\n");
}

// The caller picks the trip and local state. A saved suggestion can only name a field.
export function reviewTour(state, saved, exercise = "tour") {
  const invalid = "Check the tour sample and saved reply.";
  const trip = trips.get(exercise);
  requireThat(trip && trip.states.includes(state), invalid);
  exact(saved, ["exercise", "revision", "reply"]);
  requireThat(saved.exercise === exercise && saved.revision === 1, invalid);
  exact(saved.reply, ["field"]);
  const { field } = saved.reply;
  requireThat(typeof field === "string" && (field === "none" || Object.hasOwn(trip.booking, field)), invalid);

  // With two assigned guides, "yes" tells us at least one rides, but not how many.
  if (state !== "open" && state !== "yes") return [];
  if (field === "none" || trip.earlier[field] !== 0 || trip.booking[field] === 0) return [];
  return [trip.booking[field] === 1
    ? "Does the guide ride on the same bus?"
    : "How many of the two guides ride on the bus?"];
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const args = process.argv.slice(2);
    const pair = args[0] === "pair";
    if (pair) args.shift();
    requireThat(args.length === 1, "Choose one example.");
    const [state] = args;
    const exercise = pair ? "tour-pair" : "tour";
    const trip = trips.get(exercise);
    if (state === "--prompt") console.log(prompt(trip));
    else console.log(JSON.stringify(reviewTour(state, read(new URL(trip.saved, import.meta.url)), exercise)));
  } catch {
    console.error("Use open, onsite, decided or deferred. For pair use open, yes, onsite, one, both or deferred. " +
      "Use --prompt for either trip. Check the saved tour reply.");
    process.exitCode = 1;
  }
}
