// Blasto Vibe offline example. All three dates are Thursdays in restaurant
// local time. Only the owner chooses the hours. Nothing here updates a listing.
import { pathToFileURL } from "node:url";

const owner = Object.freeze({
  "app": "steakhouse",
  "revision": 1,
  "regularThursday": "17:00-22:00",
  "holidayDate": "2026-11-26",
  "holidayHours": "12:00-16:00"
});

const dates = ["2026-11-19", owner.holidayDate, "2026-12-03"];
const surfaces = ["website", "listing", "iosPreview", "androidPreview"];

// Fresh synthetic observations and handwritten claims for each rehearsal.
// The listing represents Google Business Profile. A missing preview gives
// no evidence about the hours a guest would see.
export function hoursExample() {
  return {
    "snapshot": {
      "app": "steakhouse",
      "revision": 1,
      "days": {
        "2026-11-19": {
          "website": "17:00-22:00", "listing": "17:00-22:00",
          "iosPreview": "17:00-22:00", "androidPreview": "17:00-22:00"
        },
        "2026-11-26": {
          "website": "12:00-16:00", "listing": "17:00-22:00",
          "iosPreview": "12:00-16:00", "androidPreview": null
        },
        "2026-12-03": {
          "website": "17:00-22:00", "listing": "17:00-22:00",
          "iosPreview": "17:00-22:00", "androidPreview": "17:00-22:00"
        }
      }
    },
    "saved": {
      "app": "steakhouse",
      "revision": 1,
      "date": "2026-11-26",
      "replies": [
        { "surface": "listing", "claim": "stale" },
        { "surface": "androidPreview", "claim": "missing" },
        { "surface": "listing", "claim": "match" },
        { "surface": "androidPreview", "claim": "stale" }
      ]
    }
  };
}

function check(ok) {
  if (!ok) throw new Error("Check the offline hours sample and its saved replies.");
}

function fields(row, keys, optional = false) {
  check(row && typeof row === "object" && !Array.isArray(row));
  const names = Object.keys(row);
  check((optional || names.length === keys.length) && names.every(key => keys.includes(key)));
}

// The sample supports one same-day interval or an explicit closure.
function statusFor(shown, expected) {
  if (shown === null) return "missing";
  if (shown === expected) return "match";
  if (shown === owner.regularThursday) return "stale";
  if (shown !== "closed") {
    check(typeof shown === "string" && /^([01]\d|2[0-3]):[0-5]\d-([01]\d|2[0-3]):[0-5]\d$/.test(shown));
    check(shown.slice(0, 5) < shown.slice(6));
  }
  return "mismatch";
}

export function reviewHours(example = hoursExample()) {
  fields(example, ["snapshot", "saved"]);
  const { snapshot, saved } = example;
  fields(snapshot, ["app", "revision", "days"]);
  fields(snapshot.days, dates);
  fields(saved, ["app", "revision", "date", "replies"]);
  for (const data of [snapshot, saved]) {
    check(data.app === owner.app && data.revision === owner.revision);
  }
  check(saved.date === owner.holidayDate && Array.isArray(saved.replies) &&
    saved.replies.length >= 1 && saved.replies.length <= 8);

  const days = {};
  for (const date of dates) {
    const observed = snapshot.days[date];
    fields(observed, surfaces, true);
    const holiday = date === owner.holidayDate;
    const expected = holiday ? owner.holidayHours : owner.regularThursday;
    const results = {};
    for (const surface of surfaces) {
      const shown = Object.hasOwn(observed, surface) ? observed[surface] : null;
      results[surface] = { status: statusFor(shown, expected), shown };
    }
    days[date] = { basis: holiday ? "holiday" : "regular", expected, results };
  }

  // Grade each suggestion against the evidence, even if other replies disagree.
  const replies = [];
  for (const reply of saved.replies) {
    fields(reply, ["surface", "claim"]);
    const { surface, claim } = reply;
    check(surfaces.includes(surface) && ["match", "missing", "stale", "mismatch"].includes(claim));
    const { status } = days[saved.date].results[surface];
    replies.push({ surface, claim, assessment: claim === status ? "useful" : "mistaken" });
  }
  return { mode: "Blasto Vibe offline hours review", app: "Alder & Ember", days, replyDate: saved.date, replies };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  console.log(JSON.stringify(reviewHours(), null, 2));
}
