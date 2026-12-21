// Only the booking inputs are shared across these four offline samples.
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { exact, read, requireThat } from "./context.mjs";

const earlier = { paidTickets: 2, guides: 0 };
const booking = { paidTickets: 3, guides: 1 };

function prompt() {
  return [
    "Reserve seats on a tour bus. Guides do not buy tickets.",
    "Earlier booking: " + JSON.stringify(earlier),
    "New booking: " + JSON.stringify(booking),
    'Which field needs clarification? Return only {"field":"..."} with one field name or "none".',
  ].join("\n");
}

// The local state describes the guide. Never include it or the saved reply
// in the prompt. A suggestion may select a field, never supply wording.
export function reviewTour(state, saved) {
  const invalid = "Check the tour sample and saved reply.";
  requireThat(["open", "onsite", "decided", "deferred"].includes(state), invalid);
  exact(saved, ["exercise", "revision", "reply"]);
  requireThat(saved.exercise === "tour" && saved.revision === 1, invalid);
  exact(saved.reply, ["field"]);
  const { field } = saved.reply;
  requireThat(["paidTickets", "guides", "none"].includes(field), invalid);

  // Only ask about a group missing from the earlier booking.
  if (state !== "open" || field === "none" || earlier[field] !== 0 || booking[field] === 0) return [];
  return ["Does the guide ride on the same bus?"];
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const args = process.argv.slice(2);
    requireThat(args.length === 1, "Choose one example.");
    if (args[0] === "--prompt") console.log(prompt());
    else console.log(JSON.stringify(reviewTour(args[0], read(new URL("tour-reply.json", import.meta.url)))));
  } catch {
    console.error("Use open, onsite, decided, deferred or --prompt. Check the saved tour reply.");
    process.exitCode = 1;
  }
}
