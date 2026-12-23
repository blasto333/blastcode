// Offline tour bookings. Run with node ai/job_132.mjs.
import assert from "node:assert/strict";
import { reviewRoundTrip } from "./tour.mjs";
import saved from "./tour-round-replies.json" with { type: "json" };

// Each date has its own copy of the same two-guide trip. Only the synthetic
// operator supplies counts and pauses. The saved replies suggest a field.
const dates = ["2028-02-28", "2028-02-29", "2028-03-01"];
const deferred = { "date": "2028-03-01", "leg": "return" };
const original = [{ "date": "2028-02-28", "leg": "return", "riding": 1 }];
const addition = { "date": "2028-02-29", "leg": "outward", "riding": 0 };
const confirmed = new Map([[0, "onsite"], [1, "one"], [2, "both"]]);

function refresh(examples) {
  const bookings = new Map(dates.map(date => [date, { outward: "open", return: "open" }]));
  bookings.get(deferred.date)[deferred.leg] = "deferred";
  for (const { date, leg, riding } of examples) {
    const trip = bookings.get(date);
    assert.equal(trip?.[leg], "open", "Choose an open ride on the schedule.");
    assert.ok(confirmed.has(riding), "Supply a count of zero, one or two guides.");
    trip[leg] = confirmed.get(riding);
  }
  return bookings;
}

function questions(bookings, replies = saved) {
  const result = [];
  for (const [date, trip] of bookings) {
    // Ask about each leg independently so the first question cannot hide another.
    for (const leg of ["outward", "return"]) {
      const drafts = reviewRoundTrip(trip.outward, trip.return, replies, leg, "only");
      for (const question of drafts) result.push({ date, leg, question });
    }
  }
  return result;
}

const baseline = refresh(original);
const before = questions(baseline);
const refreshed = refresh([...original, addition]);
const after = questions(refreshed);

const outward = "How many of the two guides ride the bus on the way out?";
const back = "How many of the two guides ride the bus on the way back?";
const previous = { date: "2028-02-28", leg: "outward", question: outward };
const answered = { date: "2028-02-29", leg: "outward", question: outward };
const home = { date: "2028-02-29", leg: "return", question: back };
const next = { date: "2028-03-01", leg: "outward", question: outward };
assert.deepEqual(before, [previous, answered, home, next]);
assert.deepEqual(after, [previous, home, next]);
assert.equal(refreshed.get("2028-02-28").return, "one");
assert.equal(refreshed.get("2028-02-29").outward, "onsite");
assert.equal(refreshed.get("2028-03-01").return, "deferred");

// A mistaken suggestion misses open rides. Silence alone cannot settle them.
const mistaken = { ...saved, outward: { ...saved.outward, reply: { field: "paidTickets" } } };
assert.deepEqual(questions(baseline, mistaken), [home]);
assert.deepEqual(questions(refreshed, mistaken), [home]);
assert.deepEqual(questions(baseline), before);
assert.throws(() => questions(refreshed, {
  ...saved, outward: { ...saved.outward, reply: { field: "assignedGuides", riding: 0 } },
}), /Unexpected fields/);
assert.throws(() => refresh([{ ...addition, date: "2027-02-29" }]), /open ride/);
assert.throws(() => refresh([...original, { ...deferred, riding: 1 }]), /open ride/);

console.log(JSON.stringify({ before, addedExample: addition, after }, null, 2));
