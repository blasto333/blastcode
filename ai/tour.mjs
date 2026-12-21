// Only these synthetic booking inputs go into the prompts.
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { exact, read, requireThat } from "./context.mjs";

const pair = {
  earlier: { paidTickets: 4, assignedGuides: 0 },
  booking: { paidTickets: 4, assignedGuides: 2 },
  states: ["open", "yes", "onsite", "one", "both", "deferred"],
};

const trips = new Map([
  ["tour", {
    earlier: { paidTickets: 2, guides: 0 },
    booking: { paidTickets: 3, guides: 1 },
    states: ["open", "onsite", "decided", "deferred"],
    question: "Does the guide ride on the same bus?",
    saved: "tour-reply.json",
  }],
  ["tour-pair", {
    ...pair,
    question: "How many of the two guides ride on the bus?",
    saved: "tour-pair-reply.json",
  }],
  ["tour-outward", {
    ...pair,
    direction: "Outward",
    question: "How many of the two guides ride the bus on the way out?",
  }],
  ["tour-return", {
    ...pair,
    direction: "Return",
    question: "How many of the two guides ride the bus on the way back?",
  }],
]);

function prompt({ earlier, booking, direction }) {
  return [
    "Reserve seats on a tour bus. Guides do not buy tickets.",
    ...(direction ? [direction + " trip."] : []),
    "Earlier booking: " + JSON.stringify(earlier),
    "New booking: " + JSON.stringify(booking),
    'Which field needs clarification? Return only {"field":"..."} with one field name or "none".',
  ].join("\n");
}

function needsCount(state) {
  return state === "open" || state === "yes";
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
  if (!needsCount(state)) return [];
  if (field === "none" || trip.earlier[field] !== 0 || trip.booking[field] === 0) return [];
  return [trip.question];
}

function checkDirection(direction) {
  requireThat(direction === "outward" || direction === "return", "Choose one direction.");
}

export function reviewRoundTrip(outward, back, saved, direction, mode = "first") {
  if (direction === undefined && mode !== "remind") direction = "outward";
  checkDirection(direction);
  requireThat(["first", "only", "remind"].includes(mode), "Choose first, only or remind.");
  exact(saved, ["outward", "return"]);
  // Validate both suggestions even when the operator wants just one ride.
  const questions = {
    outward: reviewTour(outward, saved.outward, "tour-outward"),
    return: reviewTour(back, saved.return, "tour-return"),
  };
  if (questions[direction].length) return questions[direction];
  if (mode === "first") return direction === "return" ? questions.outward : questions.return;
  // A reminder is local. It cannot reopen a paused or settled ride, or switch rides.
  const state = direction === "outward" ? outward : back;
  if (mode === "remind" && needsCount(state)) return [trips.get("tour-" + direction).question];
  return [];
}

function run(args) {
  if (args[0] === "round") {
    if (args[1] === "--prompt") {
      requireThat(args.length === 3, "Choose one direction.");
      checkDirection(args[2]);
      return prompt(trips.get("tour-" + args[2]));
    }
    requireThat(args.length === 3 || (args.length === 5 && ["--first", "--only", "--remind"].includes(args[3])),
      "Choose both legs.");
    const saved = read(new URL("tour-round-replies.json", import.meta.url));
    return JSON.stringify(reviewRoundTrip(args[1], args[2], saved, args[4], args[3]?.slice(2)));
  }
  const isPair = args[0] === "pair";
  const exercise = isPair ? "tour-pair" : "tour";
  requireThat(args.length === (isPair ? 2 : 1), "Choose one example.");
  const trip = trips.get(exercise);
  const state = args.at(-1);
  if (state === "--prompt") return prompt(trip);
  return JSON.stringify(reviewTour(state, read(new URL(trip.saved, import.meta.url)), exercise));
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    console.log(run(process.argv.slice(2)));
  } catch {
    console.error("Use open, onsite, decided or deferred. For pair use open, yes, onsite, one, both or deferred. " +
      "For round give two pair choices, outward then return. Optionally add --first, --only or --remind followed by outward or return. " +
      "Use --remind to ask about just that ride if it is open or yes, even when the reply misses the guides. " +
      "Use --prompt, pair --prompt, round --prompt outward or round --prompt return. Check the saved replies.");
    process.exitCode = 1;
  }
}
