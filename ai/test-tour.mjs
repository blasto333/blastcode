import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { read } from "./context.mjs";
import { reviewRoundTrip, reviewTour } from "./tour.mjs";

const question = "Does the guide ride on the same bus?";
const count = "How many of the two guides ride on the bus?";
const outward = "How many of the two guides ride the bus on the way out?";
const back = "How many of the two guides ride the bus on the way back?";
const command = fileURLToPath(new URL("tour.mjs", import.meta.url));

function run(status, ...args) {
  const result = spawnSync(process.execPath, [command, ...args],
    { env: {}, encoding: "utf8", timeout: 5000, maxBuffer: 4096 });
  assert.ok(!result.error && !(result.stdout + result.stderr).includes("PRIVATE"));
  assert.equal(result.status, status);
  if (status) assert.ok(!result.stdout && result.stderr.trim());
  else assert.equal(result.stderr, "");
  return result.stdout;
}

function rejectInvalid(exercise, saved, states, other) {
  const { field } = saved.reply;
  // Reject invalid suggestions even if the owner already decided.
  for (const bad of [
    null, {}, other, { ...saved, revision: 2 }, { ...saved, exercise: "shop" }, { ...saved, approved: true },
    ...[null, {}, [], other.reply, { field: "PRIVATE" }, { field: [field] }, { field: "constructor" },
      { field, expected: 5 }, { field, riding: 1 }, { field, state: "one" },
      { field, question: "PRIVATE" }, { field: "none", approved: true }]
      .map(reply => ({ ...saved, reply })),
  ]) {
    for (const state of states) {
      assert.throws(() => reviewTour(state, bad, exercise), error => !error.message.includes("PRIVATE"));
    }
  }
}

// Preferences are labels for scoring only. Two owners can have the same
// booking and reply but disagree about whether to ask now.
function tally(exercise, trials, ...choices) {
  if (!choices.length) choices = ["raw", "reviewed"];
  function score(actual, wanted) {
    if (actual === "none") return wanted === "none" ? "quiet" : "missed";
    if (wanted === "none") return "interrupted";
    return actual === wanted ? "asked" : "wrongTopic";
  }
  const empty = { asked: 0, quiet: 0, missed: 0, wrongTopic: 0, interrupted: 0 };
  const counts = Object.fromEntries(choices.map(choice => [choice, { ...empty }]));
  for (const row of trials) {
    assert.equal(row.length, choices.length + 1);
    choices.forEach((choice, index) => counts[choice][score(row[index], row.at(-1))]++);
  }
  console.log(exercise, "Handwritten trials", trials.length, counts);
  return counts;
}

function compare(exercise, saved, wording, trials) {
  return tally(exercise, trials.map(([state, field, wanted]) => {
    const selected = reviewTour(state, { ...saved, reply: { field } }, exercise);
    assert.deepEqual(selected, selected.length ? [wording] : []);
    return [field, selected.length ? saved.reply.field : "none", wanted];
  }));
}

function compareRoundTrip(saved) {
  // Each row is one review. The last two operators want different legs first.
  // Each leg has its own state, suggested field and hypothetical preference.
  const trials = [
    [["one", "none", "none"], ["yes", "assignedGuides", "assignedGuides"]],
    [["yes", "assignedGuides", "assignedGuides"], ["one", "none", "none"]],
    [["deferred", "assignedGuides", "none"], ["open", "paidTickets", "assignedGuides"]],
    [["open", "paidTickets", "assignedGuides"], ["deferred", "assignedGuides", "none"]],
    [["yes", "none", "assignedGuides"], ["onsite", "assignedGuides", "none"]],
    [["onsite", "assignedGuides", "none"], ["yes", "none", "assignedGuides"]],
    [["both", "paidTickets", "none"], ["one", "assignedGuides", "none"]],
    [["one", "assignedGuides", "none"], ["both", "paidTickets", "none"]],
    [["open", "assignedGuides", "none"], ["open", "assignedGuides", "assignedGuides"]],
    [["open", "assignedGuides", "assignedGuides"], ["open", "assignedGuides", "none"]],
  ];
  const first = [];
  const second = [];
  for (const [[a, fieldA, wantA], [b, fieldB, wantB]] of trials) {
    const selected = reviewRoundTrip(a, b, {
      outward: { ...saved.outward, reply: { field: fieldA } },
      return: { ...saved.return, reply: { field: fieldB } },
    });
    assert.ok(!selected.length || (selected.length === 1 && [outward, back].includes(selected[0])));
    first.push([fieldA, selected[0] === outward ? "assignedGuides" : "none", wantA]);
    second.push([fieldB, selected[0] === back ? "assignedGuides" : "none", wantB]);
  }
  const raw = { asked: 2, quiet: 1, missed: 1, wrongTopic: 1, interrupted: 5 };
  assert.deepEqual(tally("tour-outward", first), {
    raw, reviewed: { asked: 2, quiet: 5, missed: 2, wrongTopic: 0, interrupted: 1 },
  });
  assert.deepEqual(tally("tour-return", second), {
    raw, reviewed: { asked: 1, quiet: 6, missed: 3, wrongTopic: 0, interrupted: 0 },
  });
}

function pickRide(saved, a, b, fieldA, fieldB, direction, mode) {
  const replies = {
    outward: { ...saved.outward, reply: { field: fieldA } },
    return: { ...saved.return, reply: { field: fieldB } },
  };
  const questions = reviewRoundTrip(a, b, replies, direction, mode);
  assert.ok(questions.length <= 1);
  if (!questions.length) return "none";
  assert.ok([outward, back].includes(questions[0]));
  return questions[0] === outward ? "outward" : "return";
}

function compareOrder(saved) {
  // Two states, two suggested fields, local order and a separate scoring label.
  // The first three operators give the same inputs but want different outcomes.
  const trials = [
    ["open", "yes", "assignedGuides", "assignedGuides", "return", "return"],
    ["open", "yes", "assignedGuides", "assignedGuides", "return", "outward"],
    ["open", "yes", "assignedGuides", "assignedGuides", "return", "none"],
    ["yes", "open", "assignedGuides", "assignedGuides", "return", "return"],
    ["yes", "yes", "assignedGuides", "assignedGuides", "outward", "return"],
    ["yes", "open", "assignedGuides", "assignedGuides", "outward", "outward"],
    ["deferred", "yes", "assignedGuides", "assignedGuides", "outward", "return"],
    ["yes", "deferred", "assignedGuides", "assignedGuides", "return", "outward"],
    ["deferred", "deferred", "assignedGuides", "assignedGuides", "return", "none"],
    ["onsite", "both", "assignedGuides", "assignedGuides", "outward", "none"],
    ["open", "one", "none", "assignedGuides", "return", "outward"],
    ["both", "yes", "assignedGuides", "paidTickets", "return", "return"],
    ["open", "yes", "paidTickets", "assignedGuides", "outward", "outward"],
    ["yes", "open", "assignedGuides", "none", "outward", "none"],
    ["one", "open", "paidTickets", "assignedGuides", "outward", "return"],
    ["open", "onsite", "assignedGuides", "paidTickets", "outward", "outward"],
  ];
  const results = trials.map(([a, b, fieldA, fieldB, first, wanted]) => [
    pickRide(saved, a, b, fieldA, fieldB),
    pickRide(saved, a, b, fieldA, fieldB, first),
    wanted,
  ]);

  // A wrong direction for the trip is a miss on one leg and an interruption on the other.
  assert.deepEqual(tally("trip order", results, "default", "chosen"), {
    default: { asked: 6, quiet: 2, missed: 2, wrongTopic: 4, interrupted: 2 },
    chosen: { asked: 7, quiet: 2, missed: 2, wrongTopic: 3, interrupted: 2 },
  });
  function leg(direction) {
    const rows = results.map(row => row.map(value => value === direction ? direction : "none"));
    return tally("trip order " + direction, rows, "default", "chosen");
  }
  assert.deepEqual(leg("outward"), {
    default: { asked: 4, quiet: 5, missed: 2, wrongTopic: 0, interrupted: 5 },
    chosen: { asked: 3, quiet: 8, missed: 3, wrongTopic: 0, interrupted: 2 },
  });
  assert.deepEqual(leg("return"), {
    default: { asked: 2, quiet: 9, missed: 4, wrongTopic: 0, interrupted: 1 },
    chosen: { asked: 4, quiet: 7, missed: 2, wrongTopic: 0, interrupted: 3 },
  });
}

function compareWaiting(saved) {
  // A separate author supplied the preferred ride, states, fields and scoring label.
  // Score each trip once. The last column never goes into either review.
  function compareTrips(name, trials) {
    const results = trials.map(([direction, a, b, fieldA, fieldB, wanted]) => [
      pickRide(saved, a, b, fieldA, fieldB, direction, "first"),
      pickRide(saved, a, b, fieldA, fieldB, direction, "only"),
      wanted,
    ]);
    return tally(name, results, "first", "only");
  }

  assert.deepEqual(compareTrips("ask or wait", [
    ["outward", "open", "open", "assignedGuides", "assignedGuides", "outward"],
    ["return", "yes", "yes", "assignedGuides", "assignedGuides", "return"],
    ["outward", "open", "yes", "paidTickets", "assignedGuides", "return"],
    ["return", "open", "open", "assignedGuides", "none", "outward"],
    ["outward", "open", "yes", "none", "assignedGuides", "none"],
    ["return", "yes", "open", "assignedGuides", "paidTickets", "none"],
    ["outward", "onsite", "open", "assignedGuides", "assignedGuides", "return"],
    ["return", "yes", "onsite", "assignedGuides", "paidTickets", "outward"],
    ["return", "open", "deferred", "assignedGuides", "assignedGuides", "outward"],
    ["outward", "deferred", "yes", "none", "assignedGuides", "none"],
    ["outward", "one", "yes", "assignedGuides", "assignedGuides", "return"],
    ["return", "open", "both", "assignedGuides", "none", "outward"],
    ["outward", "yes", "both", "assignedGuides", "paidTickets", "outward"],
    ["return", "one", "open", "none", "assignedGuides", "return"],
    ["outward", "onsite", "deferred", "paidTickets", "assignedGuides", "none"],
    ["return", "yes", "open", "assignedGuides", "assignedGuides", "none"],
  ]), {
    first: { asked: 11, quiet: 1, missed: 0, wrongTopic: 0, interrupted: 4 },
    only: { asked: 4, quiet: 4, missed: 7, wrongTopic: 0, interrupted: 1 },
  });

  // Four follow-ups focus on an open ride without a useful suggestion.
  // The first two repeat inputs above with different operator preferences.
  assert.deepEqual(compareTrips("open ride follow-ups", [
    ["outward", "open", "yes", "paidTickets", "assignedGuides", "outward"],
    ["return", "open", "open", "assignedGuides", "none", "none"],
    ["return", "onsite", "open", "assignedGuides", "none", "return"],
    ["outward", "open", "open", "none", "assignedGuides", "return"],
  ]), {
    first: { asked: 1, quiet: 0, missed: 1, wrongTopic: 1, interrupted: 1 },
    only: { asked: 0, quiet: 1, missed: 3, wrongTopic: 0, interrupted: 0 },
  });
}

function comparePauses(saved) {
  // A separate author chose the states, suggested fields and desired outcome.
  // Only the scorer sees the last column. Each trip counts once per choice.
  const trips = [
    // The same booking can reach a dispatcher ready to count or one stepping away.
    ["deferred", "open", "assignedGuides", "assignedGuides", "return"],
    ["deferred", "open", "assignedGuides", "assignedGuides", "none"],
    ["yes", "deferred", "assignedGuides", "assignedGuides", "outward"],
    ["yes", "deferred", "assignedGuides", "assignedGuides", "none"],
    // The deferred ride has no useful suggestion.
    ["deferred", "yes", "none", "assignedGuides", "return"],
    ["open", "deferred", "assignedGuides", "paidTickets", "outward"],
    ["deferred", "yes", "paidTickets", "assignedGuides", "none"],
    ["open", "deferred", "assignedGuides", "none", "outward"],
    // Here the ride that can still be discussed lacks a useful suggestion.
    ["deferred", "open", "assignedGuides", "none", "return"],
    ["deferred", "open", "assignedGuides", "none", "none"],
    ["yes", "deferred", "paidTickets", "assignedGuides", "outward"],
    ["yes", "deferred", "paidTickets", "assignedGuides", "none"],
    // The other count is already settled or on hold.
    ["deferred", "onsite", "assignedGuides", "assignedGuides", "none"],
    ["one", "deferred", "assignedGuides", "none", "none"],
    ["deferred", "both", "none", "assignedGuides", "none"],
    ["deferred", "deferred", "assignedGuides", "assignedGuides", "none"],
  ];
  const pause = state => ["open", "yes"].includes(state) ? "deferred" : state;
  const results = trips.map(([a, b, fieldA, fieldB, wanted]) => [
    pickRide(saved, a, b, fieldA, fieldB),
    pickRide(saved, pause(a), pause(b), fieldA, fieldB),
    wanted,
  ]);
  assert.deepEqual(tally("pause questions", results, "deferOne", "pauseBoth"), {
    deferOne: { asked: 5, quiet: 6, missed: 2, wrongTopic: 0, interrupted: 3 },
    pauseBoth: { asked: 0, quiet: 9, missed: 7, wrongTopic: 0, interrupted: 0 },
  });
}

function compareReminders(saved) {
  // Independent synthetic trips. Only the scorer sees the final preference.
  // The first two dispatchers see the same booking, but one is on another call.
  const trips = [
    ["return", "deferred", "yes", "paidTickets", "assignedGuides", "return"],
    ["return", "deferred", "yes", "paidTickets", "assignedGuides", "none"],
    ["outward", "open", "deferred", "assignedGuides", "none", "none"],
    ["outward", "open", "deferred", "assignedGuides", "none", "outward"],
    ["return", "deferred", "open", "assignedGuides", "assignedGuides", "return"],
    ["outward", "yes", "deferred", "assignedGuides", "assignedGuides", "outward"],
    ["return", "deferred", "open", "none", "assignedGuides", "none"],
    ["outward", "yes", "deferred", "assignedGuides", "paidTickets", "outward"],
    // The selected ride is open but its reply misses the guides.
    ["return", "deferred", "yes", "assignedGuides", "none", "return"],
    ["outward", "open", "deferred", "paidTickets", "assignedGuides", "outward"],
    ["return", "deferred", "open", "assignedGuides", "paidTickets", "none"],
    ["outward", "yes", "deferred", "none", "assignedGuides", "outward"],
    // The operator already knows how many guides ride.
    ["return", "deferred", "onsite", "assignedGuides", "assignedGuides", "none"],
    ["outward", "both", "deferred", "assignedGuides", "assignedGuides", "none"],
    ["return", "deferred", "one", "none", "assignedGuides", "none"],
    ["outward", "onsite", "deferred", "paidTickets", "assignedGuides", "none"],
  ];
  const results = trips.map(([direction, a, b, fieldA, fieldB, wanted]) => [
    pickRide(saved, a, b, fieldA, fieldB, direction, "only"),
    pickRide(saved, a, b, fieldA, fieldB, direction, "remind"),
    wanted,
  ]);
  assert.deepEqual(tally("resume one ride", results, "wait", "remind"), {
    wait: { asked: 5, quiet: 5, missed: 3, wrongTopic: 0, interrupted: 3 },
    remind: { asked: 8, quiet: 4, missed: 0, wrongTopic: 0, interrupted: 4 },
  });
}

// Only this test remembers earlier visits. Validate both suggestions every time,
// even when the timing rule will suppress the question.
function reminders(saved, direction, visits) {
  const questions = visits.map(([state, field]) => direction === "outward"
    ? pickRide(saved, state, "deferred", field, "assignedGuides", direction, "remind")
    : pickRide(saved, "deferred", state, "assignedGuides", field, direction, "remind"));
  for (const question of questions.slice(0, -1)) assert.equal(question, direction);
  const repeat = questions.at(-1);
  assert.ok(repeat === "none" || repeat === direction);

  const [previous, previousField] = visits.at(-2);
  const [current, field] = visits.at(-1);
  const confirmed = previous === "open" && current === "yes";
  const withdrawn = previous === "yes" && current === "open";
  const eitherChange = confirmed || withdrawn ? repeat : "none";
  const nowGuides = field === "assignedGuides" && previousField !== field;
  return {
    once: repeat === questions[0] ? "none" : repeat,
    repeat,
    newInfo: confirmed ? repeat : "none",
    eitherChange,
    countOrGuide: nowGuides ? repeat : eitherChange,
  };
}

function compareRepeatReminders(saved) {
  function followUp(direction, previous, current, field) {
    const { once, repeat, newInfo } = reminders(saved, direction, [[previous, field], [current, field]]);
    return [once, repeat, newInfo];
  }

  // Check individual transitions as well as totals. Losing a confirmation is not a new one.
  for (const [previous, current, expected] of [
    ["open", "yes", "return"], ["yes", "yes", "none"], ["open", "open", "none"], ["yes", "open", "none"],
  ]) {
    assert.deepEqual(followUp("return", previous, current, "none"), ["none", "return", expected]);
  }

  function compareVisits(name, visits) {
    const results = visits.map(([direction, previous, current, field, wanted]) =>
      [...followUp(direction, previous, current, field), wanted]);
    return tally(name, results, "once", "repeat", "newInfo");
  }

  // Keep the earlier trials intact. Every first visit started at open.
  function fromOpen(visits) {
    return visits.map(([direction, ...visit]) => [direction, "open", ...visit]);
  }

  // Same information, different plans. One dispatcher needs a count before printing
  // the morning list. Another has only come back to correct a name.
  const earlierOpen = fromOpen([
    ["outward", "open", "assignedGuides", "outward"],
    ["outward", "open", "assignedGuides", "none"],
    ["return", "open", "paidTickets", "return"],
    ["return", "open", "paidTickets", "none"],
    ["outward", "yes", "none", "outward"],
    ["outward", "yes", "none", "none"],
    ["return", "yes", "assignedGuides", "return"],
    ["return", "yes", "assignedGuides", "none"],
  ]);

  // Two dispatchers want to revisit a pause and one wants to double-check a seat.
  // A preference alone cannot reopen any of these counts.
  const earlierPausedOrSettled = fromOpen([
    ["outward", "deferred", "paidTickets", "none"],
    ["outward", "deferred", "paidTickets", "outward"],
    ["return", "deferred", "none", "none"],
    ["return", "deferred", "none", "return"],
    ["outward", "onsite", "assignedGuides", "none"],
    ["return", "one", "paidTickets", "none"],
    ["outward", "both", "none", "none"],
    ["return", "one", "paidTickets", "return"],
  ]);

  // Independent follow-ups. The other ride stays deferred throughout.
  const freshOpen = [
    ["outward", "open", "open", "paidTickets", "outward"],
    ["outward", "open", "open", "paidTickets", "none"],
    ["return", "open", "open", "none", "return"],
    ["return", "open", "open", "none", "none"],
    ["outward", "yes", "yes", "assignedGuides", "outward"],
    ["outward", "yes", "yes", "assignedGuides", "none"],
    ["return", "yes", "yes", "paidTickets", "return"],
    ["return", "yes", "yes", "paidTickets", "none"],
    ["outward", "open", "yes", "assignedGuides", "outward"],
    ["outward", "open", "yes", "assignedGuides", "none"],
    ["return", "open", "yes", "none", "return"],
    ["return", "open", "yes", "none", "none"],
  ];
  const freshPausedOrSettled = [
    ["outward", "open", "onsite", "paidTickets", "none"],
    ["return", "yes", "onsite", "paidTickets", "none"],
    ["outward", "yes", "one", "none", "none"],
    ["return", "open", "both", "assignedGuides", "none"],
    ["outward", "open", "deferred", "assignedGuides", "none"],
    ["return", "yes", "deferred", "none", "none"],
    ["outward", "yes", "both", "paidTickets", "none"],
    ["return", "open", "one", "assignedGuides", "none"],
  ];

  // Ignore the preference when checking for overlap between the two sets.
  const inputs = visit => JSON.stringify(visit.slice(0, 4));
  const earlier = new Set([...earlierOpen, ...earlierPausedOrSettled].map(inputs));
  const fresh = [...freshOpen, ...freshPausedOrSettled];
  for (const visit of fresh) {
    assert.ok(!earlier.has(inputs(visit)), "Fresh follow-up repeats an earlier input");
  }
  // Each fresh open pair deliberately shares its inputs but has opposite preferences.
  for (let i = 0; i < freshOpen.length; i += 2) {
    const [ask, wait] = freshOpen.slice(i, i + 2);
    assert.equal(inputs(ask), inputs(wait));
    assert.equal(ask[4], ask[0]);
    assert.equal(wait[4], "none");
  }

  assert.deepEqual(compareVisits("second visit, count still open", earlierOpen), {
    once: { asked: 0, quiet: 4, missed: 4, wrongTopic: 0, interrupted: 0 },
    repeat: { asked: 4, quiet: 0, missed: 0, wrongTopic: 0, interrupted: 4 },
    newInfo: { asked: 2, quiet: 2, missed: 2, wrongTopic: 0, interrupted: 2 },
  });
  const quiet = { asked: 0, quiet: 5, missed: 3, wrongTopic: 0, interrupted: 0 };
  assert.deepEqual(compareVisits("second visit, paused or settled", earlierPausedOrSettled),
    { once: quiet, repeat: quiet, newInfo: quiet });

  assert.deepEqual(compareVisits("fresh follow-ups, count still open", freshOpen), {
    once: { asked: 0, quiet: 6, missed: 6, wrongTopic: 0, interrupted: 0 },
    repeat: { asked: 6, quiet: 0, missed: 0, wrongTopic: 0, interrupted: 6 },
    newInfo: { asked: 2, quiet: 4, missed: 4, wrongTopic: 0, interrupted: 2 },
  });
  const settled = { asked: 0, quiet: 8, missed: 0, wrongTopic: 0, interrupted: 0 };
  assert.deepEqual(compareVisits("fresh follow-ups, paused or settled", freshPausedOrSettled),
    { once: settled, repeat: settled, newInfo: settled });

  const known = new Set([...earlier, ...fresh.map(inputs)]);
  compareThirdVisits(saved, known);
}

function compareThirdVisits(saved, known) {
  // Independent histories. Only the scorer sees the final preference.
  // Compare visits two and three, even when the first and third states match.
  const confirmations = [
    ["outward", "open", "open", "yes", "paidTickets", "outward"],
    ["return", "open", "open", "yes", "paidTickets", "none"],
    ["outward", "yes", "open", "yes", "paidTickets", "outward"],
    ["return", "yes", "open", "yes", "paidTickets", "return"],
  ];
  const withdrawals = [
    ["outward", "yes", "yes", "open", "assignedGuides", "outward"],
    ["return", "yes", "yes", "open", "none", "none"],
    ["outward", "open", "yes", "open", "none", "none"],
    ["return", "open", "yes", "open", "assignedGuides", "return"],
    ["outward", "open", "yes", "open", "assignedGuides", "undecided"],
    ["return", "yes", "yes", "open", "paidTickets", "undecided"],
  ];
  const unchanged = [
    ["outward", "open", "open", "open", "none", "none"],
    ["return", "yes", "yes", "yes", "assignedGuides", "none"],
    ["outward", "open", "yes", "yes", "none", "none"],
    ["return", "yes", "open", "open", "assignedGuides", "none"],
  ];
  const pausedOrSettled = [
    ["outward", "open", "yes", "onsite", "paidTickets", "none"],
    ["return", "yes", "yes", "onsite", "assignedGuides", "none"],
    ["outward", "yes", "yes", "one", "assignedGuides", "none"],
    ["return", "open", "yes", "both", "none", "none"],
    ["outward", "open", "open", "deferred", "none", "none"],
    ["return", "yes", "open", "deferred", "paidTickets", "none"],
  ];

  const histories = new Set();
  const scored = [];
  let undecided = 0;
  for (const group of [confirmations, withdrawals, unchanged, pausedOrSettled]) {
    for (const [direction, first, previous, current, field, wanted] of group) {
      // Neither the preference nor the extra visit can disguise an old follow-up.
      const pair = JSON.stringify([direction, previous, current, field]);
      assert.ok(!known.has(pair), "Third visit repeats an earlier follow-up");
      const key = JSON.stringify([direction, first, previous, current, field]);
      assert.ok(!histories.has(key), "Duplicate third visit");
      histories.add(key);

      const visits = [first, previous, current].map(state => [state, field]);
      const { repeat, newInfo, eitherChange, countOrGuide } = reminders(saved, direction, visits);
      assert.equal(countOrGuide, eitherChange);
      assert.equal(repeat, group === pausedOrSettled ? "none" : direction);
      assert.equal(newInfo, group === confirmations ? direction : "none");
      assert.equal(eitherChange, group === confirmations || group === withdrawals ? direction : "none");
      if (wanted === "undecided") undecided++;
      else {
        assert.ok(wanted === "none" || wanted === direction);
        scored.push([newInfo, eitherChange, wanted]);
      }
    }
  }
  assert.equal(undecided, 2);
  console.log("Third visits without a preference excluded from scoring", undecided);
  assert.deepEqual(tally("third visit", scored, "newInfo", "eitherChange"), {
    newInfo: { asked: 3, quiet: 12, missed: 2, wrongTopic: 0, interrupted: 1 },
    eitherChange: { asked: 5, quiet: 10, missed: 0, wrongTopic: 0, interrupted: 3 },
  });
}

function compareChangedSuggestions(saved) {
  // Independent two-visit trips. Only the last column describes the operator's preference.
  // Keep the count unchanged in the first two groups to isolate the suggestion.
  const nowGuides = [
    ["outward", "open", "open", "none", "assignedGuides", "outward"],
    ["return", "yes", "yes", "paidTickets", "assignedGuides", "none"],
    ["return", "open", "open", "paidTickets", "assignedGuides", "return"],
    ["outward", "yes", "yes", "none", "assignedGuides", "undecided"],
    ["return", "open", "open", "none", "assignedGuides", "none"],
    ["outward", "yes", "yes", "paidTickets", "assignedGuides", "outward"],
    ["outward", "open", "open", "paidTickets", "assignedGuides", "none"],
    ["return", "yes", "yes", "none", "assignedGuides", "return"],
  ];
  const otherSuggestions = [
    ["return", "yes", "yes", "assignedGuides", "none", "return"],
    ["outward", "open", "open", "paidTickets", "none", "none"],
    ["outward", "yes", "yes", "none", "paidTickets", "none"],
    ["return", "open", "open", "assignedGuides", "paidTickets", "undecided"],
  ];
  const countChanges = [
    ["outward", "yes", "open", "paidTickets", "assignedGuides", "none"],
    ["return", "open", "yes", "assignedGuides", "none", "return"],
    ["return", "yes", "open", "none", "paidTickets", "return"],
    ["outward", "open", "yes", "none", "assignedGuides", "outward"],
  ];
  const pausedOrSettled = [
    ["outward", "open", "deferred", "none", "assignedGuides", "none"],
    ["return", "yes", "onsite", "paidTickets", "assignedGuides", "none"],
    ["outward", "yes", "one", "paidTickets", "assignedGuides", "none"],
    ["return", "open", "both", "none", "assignedGuides", "none"],
  ];

  // Reject a bad field on either visit before deciding whether to repeat.
  for (const visits of [
    [["open", "PRIVATE"], ["open", "assignedGuides"]],
    [["open", "none"], ["deferred", "PRIVATE"]],
  ]) {
    assert.throws(() => reminders(saved, "return", visits), /Check the tour sample and saved reply/);
  }

  const histories = new Set();
  const scored = [];
  const guideScores = [];
  for (const group of [nowGuides, otherSuggestions, countChanges, pausedOrSettled]) {
    for (const [direction, previous, current, before, after, wanted] of group) {
      // All earlier histories kept the same field. Ignore preferences when checking for repeats.
      assert.notEqual(before, after);
      const key = JSON.stringify([direction, previous, current, before, after]);
      assert.ok(!histories.has(key), "Duplicate change of suggestion");
      histories.add(key);
      if (group === nowGuides || group === otherSuggestions) assert.equal(previous, current);
      if (group === nowGuides || group === pausedOrSettled) assert.equal(after, "assignedGuides");

      const visits = [[previous, before], [current, after]];
      const { repeat, eitherChange, countOrGuide } = reminders(saved, direction, visits);
      assert.equal(repeat, group === pausedOrSettled ? "none" : direction);
      assert.equal(eitherChange, group === countChanges ? direction : "none");
      assert.equal(countOrGuide, group === countChanges || group === nowGuides ? direction : "none");

      if (wanted === "undecided") continue;
      assert.ok(wanted === "none" || wanted === direction);
      const result = [eitherChange, countOrGuide, wanted];
      scored.push(result);
      if (group === nowGuides) guideScores.push(result);
    }
  }
  assert.equal(nowGuides.length, 8);
  assert.equal(histories.size - scored.length, 2);
  console.log("Changed suggestions without a preference excluded from scoring", histories.size - scored.length);
  assert.deepEqual(tally("new guide suggestion, unchanged count", guideScores, "eitherChange", "countOrGuide"), {
    eitherChange: { asked: 0, quiet: 3, missed: 4, wrongTopic: 0, interrupted: 0 },
    countOrGuide: { asked: 4, quiet: 0, missed: 0, wrongTopic: 0, interrupted: 3 },
  });
  assert.deepEqual(tally("all changed suggestions", scored, "eitherChange", "countOrGuide"), {
    eitherChange: { asked: 3, quiet: 9, missed: 5, wrongTopic: 0, interrupted: 1 },
    countOrGuide: { asked: 7, quiet: 6, missed: 1, wrongTopic: 0, interrupted: 4 },
  });
}

function compareReturningGuides(saved) {
  // Independent three-visit histories. Start with a guide suggestion and keep the count open.
  // Only the scorer uses the last column, the dispatcher's preference on visit three.
  const trials = [
    ["outward", "open", "none", "assignedGuides", "none"],
    ["outward", "yes", "none", "assignedGuides", "outward"],
    ["return", "open", "none", "assignedGuides", "return"],
    ["return", "yes", "none", "assignedGuides", "none"],
    ["outward", "open", "paidTickets", "assignedGuides", "outward"],
    ["outward", "yes", "paidTickets", "assignedGuides", "none"],
    ["return", "open", "paidTickets", "assignedGuides", "undecided"],
    ["return", "yes", "paidTickets", "assignedGuides", "return"],
    // The suggestion never returns to guides.
    ["outward", "open", "none", "none", "outward"],
    ["outward", "yes", "paidTickets", "none", "none"],
    ["return", "open", "none", "paidTickets", "none"],
    ["return", "yes", "paidTickets", "paidTickets", "undecided"],
  ];

  const histories = new Set();
  const afterSilence = [];
  const scored = [];
  for (const [direction, state, middle, last, wanted] of trials) {
    assert.ok(["open", "yes"].includes(state));
    assert.ok(["none", "paidTickets"].includes(middle));
    const visits = ["assignedGuides", middle, last].map(field => [state, field]);
    const key = JSON.stringify([direction, visits]);
    assert.ok(!histories.has(key), "Duplicate three-visit suggestion history");
    histories.add(key);

    // --remind offers a question on every open visit. Both timing rules suppress the middle one.
    const second = reminders(saved, direction, visits.slice(0, 2));
    assert.equal(second.once, "none");
    assert.equal(second.countOrGuide, "none");
    const { once, countOrGuide: repeatOnGuides } = reminders(saved, direction, visits);
    assert.equal(once, "none");
    assert.equal(repeatOnGuides, last === "assignedGuides" ? direction : "none");

    if (wanted === "undecided") continue;
    assert.ok(wanted === "none" || wanted === direction);
    const result = [once, repeatOnGuides, wanted];
    scored.push(result);
    if (middle === "none" && last === "assignedGuides") afterSilence.push(result);
  }
  assert.equal(trials.length - scored.length, 2);
  console.log("Third visits with changing suggestions excluded for no preference", trials.length - scored.length);
  const tickets = trials.filter(([, , , last]) => last === "paidTickets").length;
  assert.equal(tickets, 2);
  console.log("Third visits suggesting tickets instead of guides, including undecided visits", tickets);
  assert.deepEqual(tally("guides after silence", afterSilence, "once", "repeatOnGuides"), {
    once: { asked: 0, quiet: 2, missed: 2, wrongTopic: 0, interrupted: 0 },
    repeatOnGuides: { asked: 2, quiet: 0, missed: 0, wrongTopic: 0, interrupted: 2 },
  });
  assert.deepEqual(tally("all third visits with changing suggestions", scored, "once", "repeatOnGuides"), {
    once: { asked: 0, quiet: 5, missed: 5, wrongTopic: 0, interrupted: 0 },
    repeatOnGuides: { asked: 4, quiet: 2, missed: 1, wrongTopic: 0, interrupted: 3 },
  });

  // Outside the scores, distinguish a withdrawal (open) from a pause or an answer, including zero.
  for (const direction of ["outward", "return"]) {
    for (const state of ["open", "deferred", "onsite", "one", "both"]) {
      const visits = [["yes", "assignedGuides"], ["yes", "none"], [state, "assignedGuides"]];
      const { once, countOrGuide } = reminders(saved, direction, visits);
      assert.equal(once, "none");
      assert.equal(countOrGuide, state === "open" ? direction : "none");
    }
  }
  assert.throws(() => reminders(saved, "return", [
    ["open", "assignedGuides"], ["open", "PRIVATE"], ["open", "assignedGuides"],
  ]), /Check the tour sample and saved reply/);
}

function checkRoundTrip(single, pair) {
  const saved = read(new URL("tour-round-replies.json", import.meta.url));
  const states = ["open", "yes", "onsite", "one", "both", "deferred"];
  const fields = ["assignedGuides", "none", "paidTickets"];
  const useful = (state, field) => ["open", "yes"].includes(state) && field === "assignedGuides";
  for (const a of states) {
    for (const b of states) {
      for (const fieldA of fields) {
        for (const fieldB of fields) {
          const pick = (direction, mode) => pickRide(saved, a, b, fieldA, fieldB, direction, mode);
          const out = useful(a, fieldA);
          const home = useful(b, fieldB);
          assert.equal(pick(), out ? "outward" : home ? "return" : "none");
          assert.equal(pick("outward"), pick());
          assert.equal(pick("return"), home ? "return" : out ? "outward" : "none");
          assert.equal(pick("outward", "only"), out ? "outward" : "none");
          assert.equal(pick("return", "only"), home ? "return" : "none");
          assert.equal(pick("outward", "remind"), ["open", "yes"].includes(a) ? "outward" : "none");
          assert.equal(pick("return", "remind"), ["open", "yes"].includes(b) ? "return" : "none");
        }
      }
    }
  }
  for (const invalid of [null, true, ["return"], "", "PRIVATE", "constructor"]) {
    assert.throws(() => reviewRoundTrip("deferred", "deferred", saved, invalid), /Choose one direction/);
    assert.throws(() => reviewRoundTrip("open", "open", saved, "return", invalid), /Choose first, only or remind/);
  }
  assert.throws(() => reviewRoundTrip("open", "open", saved, undefined, "remind"), /Choose one direction/);
  assert.deepEqual(JSON.parse(run(0, "round", "open", "open")), [outward]);
  assert.deepEqual(JSON.parse(run(0, "round", "open", "open", "--first", "outward")), [outward]);
  assert.deepEqual(JSON.parse(run(0, "round", "open", "open", "--first", "return")), [back]);
  assert.deepEqual(JSON.parse(run(0, "round", "open", "deferred", "--first", "return")), [outward]);
  assert.deepEqual(JSON.parse(run(0, "round", "deferred", "deferred", "--first", "return")), []);
  // Pause both counts, then discuss one at a time. A confirmed zero stays settled.
  assert.deepEqual(JSON.parse(run(0, "round", "deferred", "deferred")), []);
  assert.deepEqual(JSON.parse(run(0, "round", "deferred", "open")), [back]);
  assert.deepEqual(JSON.parse(run(0, "round", "deferred", "onsite")), []);
  assert.deepEqual(JSON.parse(run(0, "round", "yes", "onsite")), [outward]);
  assert.deepEqual(JSON.parse(run(0, "round", "open", "deferred", "--only", "return")), []);
  assert.deepEqual(JSON.parse(run(0, "round", "open", "yes", "--only", "return")), [back]);
  assert.deepEqual(JSON.parse(run(0, "round", "yes", "open", "--only", "outward")), [outward]);
  assert.deepEqual(JSON.parse(run(0, "round", "onsite", "open", "--only", "outward")), []);
  assert.deepEqual(JSON.parse(run(0, "round", "deferred", "open", "--remind", "return")), [back]);
  assert.deepEqual(JSON.parse(run(0, "round", "yes", "deferred", "--remind", "outward")), [outward]);
  assert.deepEqual(JSON.parse(run(0, "round", "open", "deferred", "--remind", "return")), []);
  assert.deepEqual(JSON.parse(run(0, "round", "deferred", "onsite", "--remind", "return")), []);
  assert.deepEqual(JSON.parse(run(0, "round", "deferred", "deferred", "--remind", "outward")), []);
  assert.deepEqual(JSON.parse(run(0, "round", "open", "both")), [outward]);
  assert.deepEqual(JSON.parse(run(0, "round", "one", "open")), [back]);
  assert.deepEqual(JSON.parse(run(0, "round", "one", "yes")), [back]);
  assert.deepEqual(JSON.parse(run(0, "round", "one", "both")), []);
  assert.deepEqual(JSON.parse(run(0, "round", "one", "deferred")), []);
  for (const args of [[], ["one"], ["one", "PRIVATE"], ["decided", "open"], ["open", "one", "one"],
    ["open", "open", "--first"], ["open", "open", "--first", "PRIVATE"], ["open", "open", "first", "return"],
    ["open", "open", "--first", "return", "--first", "outward"], ["PRIVATE", "open", "--first", "return"],
    ["open", "PRIVATE", "--first", "outward"], ["--prompt", "outward", "--first", "return"],
    ["open", "open", "--only"], ["open", "open", "--only", "PRIVATE"], ["open", "open", "only", "return"],
    ["open", "yes", "--first", "outward", "--only", "return"], ["open", "open", "--only", "return", "--first", "return"],
    ["yes", "open", "--only", "return", "--only", "outward"], ["--prompt", "return", "--only", "return"],
    ["PRIVATE", "open", "--only", "return"], ["yes", "PRIVATE", "--only", "outward"],
    ["open", "open", "--remind"], ["open", "open", "--remind", "PRIVATE"], ["open", "open", "remind", "return"],
    ["open", "deferred", "--remind", "outward", "--only", "return"], ["--prompt", "outward", "--remind", "return"],
    ["PRIVATE", "open", "--remind", "return"], ["yes", "PRIVATE", "--remind", "outward"],
    ["", "deferred", "--remind", "outward"], ["deferred", "", "--remind", "return"],
    ["--prompt"], ["--prompt", "pair"], ["--prompt", "PRIVATE"], ["--prompt", "outward", "one"]]) {
    run(1, "round", ...args);
  }
  rejectInvalid("tour-outward", saved.outward, states, single);
  rejectInvalid("tour-return", saved.return, states, single);
  const invalidReplies = [
    null, {}, pair, { outward: saved.outward }, { ...saved, approved: true },
    { return: saved.return }, { ...saved, first: "return" }, { ...saved, only: "return" },
    { ...saved, remind: "outward" },
    { ...saved, asked: ["return"] },
    { ...saved, previous: "PRIVATE" },
    { ...saved, history: ["yes", "PRIVATE"] },
    { ...saved, previousField: "PRIVATE" },
    { ...saved, return: { ...saved.return, reply: { field: "assignedGuides", wanted: "PRIVATE" } } },
    { ...saved, return: { ...saved.return, reply: { field: "none", eitherChange: true } } },
    { ...saved, outward: { ...saved.outward, reply: { field: "none", newInfo: true } } },
    { ...saved, return: { ...saved.return, reply: { field: "none", repeat: "PRIVATE" } } },
    { ...saved, outward: { ...saved.outward, reply: { field: "none", remind: "PRIVATE" } } },
    { ...saved, deferred: ["outward", "return"] },
    { ...saved, return: { ...saved.return, reply: { field: "none", deferred: "PRIVATE" } } },
    { ...saved, return: { ...saved.return, reply: { field: "none", only: "return" } } },
    { ...saved, outward: { ...saved.outward, reply: { field: "PRIVATE" } } },
    { ...saved, outward: { ...saved.outward, reply: { field: "assignedGuides", first: "return" } } },
    { outward: saved.return, return: saved.outward }, { ...saved, return: saved.outward },
    { ...saved, outward: pair }, { ...saved, return: { ...saved.return, revision: 2 } },
    { ...saved, return: { ...saved.return, reply: { field: "assignedGuides", answer: "PRIVATE" } } },
  ];
  for (const bad of invalidReplies) {
    for (const [a, b] of [["open", "open"], ["one", "one"], ["deferred", "deferred"],
      ["deferred", "open"], ["yes", "deferred"]]) {
      for (const [direction, mode] of [[], ["outward"], ["return"], ["outward", "only"], ["return", "only"],
        ["outward", "remind"], ["return", "remind"]]) {
        assert.throws(() => reviewRoundTrip(a, b, bad, direction, mode), error => !error.message.includes("PRIVATE"));
      }
    }
  }
  console.log("Rejected round-trip samples excluded from scoring", invalidReplies.length);
  compareRoundTrip(saved);
  compareOrder(saved);
  compareWaiting(saved);
  comparePauses(saved);
  compareReminders(saved);
  compareRepeatReminders(saved);
  compareChangedSuggestions(saved);
  compareReturningGuides(saved);
}

export function checkTour() {
  const saved = read(new URL("tour-reply.json", import.meta.url));
  const pair = read(new URL("tour-pair-reply.json", import.meta.url));
  const prompt = run(0, "--prompt");
  const pairPrompt = run(0, "pair", "--prompt");
  const outPrompt = run(0, "round", "--prompt", "outward");
  const backPrompt = run(0, "round", "--prompt", "return");
  const intro = 'Reserve seats on a tour bus. Guides do not buy tickets.\n';
  const format = 'Which field needs clarification? Return only {"field":"..."} with one field name or "none".\n';
  assert.equal(prompt, intro + 'Earlier booking: {"paidTickets":2,"guides":0}\n' +
    'New booking: {"paidTickets":3,"guides":1}\n' + format);
  assert.equal(pairPrompt, intro + 'Earlier booking: {"paidTickets":4,"assignedGuides":0}\n' +
    'New booking: {"paidTickets":4,"assignedGuides":2}\n' + format);
  assert.equal(outPrompt, pairPrompt.replace(intro, intro + "Outward trip.\n"));
  assert.equal(backPrompt, pairPrompt.replace(intro, intro + "Return trip.\n"));
  assert.equal(Buffer.byteLength(prompt), 236);
  assert.equal(Buffer.byteLength(pairPrompt), 252);
  assert.equal(Buffer.byteLength(outPrompt), 266);
  assert.equal(Buffer.byteLength(backPrompt), 265);
  console.log("Tour prompt UTF-8 bytes", Buffer.byteLength(prompt), "Pair", Buffer.byteLength(pairPrompt),
    "Outward", Buffer.byteLength(outPrompt), "Return", Buffer.byteLength(backPrompt));

  assert.deepEqual(JSON.parse(run(0, "open")), [question]);
  for (const state of ["onsite", "decided", "deferred"]) {
    assert.deepEqual(JSON.parse(run(0, state)), []);
  }
  for (const state of ["open", "yes"]) {
    assert.deepEqual(JSON.parse(run(0, "pair", state)), [count]);
  }
  for (const state of ["onsite", "one", "both", "deferred"]) {
    assert.deepEqual(JSON.parse(run(0, "pair", state)), []);
  }
  for (const args of [[], ["PRIVATE"], ["--prompt", "open"], ["open", "PRIVATE"], ["yes"], ["pair"],
    ["pair", "decided"], ["pair", "PRIVATE"], ["pair", "--prompt", "one"],
    ["open", "--only", "return"], ["pair", "open", "--only", "outward"],
    ["open", "--remind", "outward"], ["pair", "open", "--remind", "return"],
    ["open", "--first", "return"], ["pair", "open", "--first", "return"]]) run(1, ...args);
  rejectInvalid("tour", saved, ["open", "onsite", "decided", "deferred"], pair);
  rejectInvalid("tour-pair", pair, ["open", "yes", "onsite", "one", "both", "deferred"], saved);

  assert.deepEqual(compare("tour", saved, question, [
    ["open", "guides", "guides"],
    ["onsite", "guides", "none"],
    ["decided", "guides", "none"],
    ["deferred", "guides", "none"],
    ["open", "paidTickets", "guides"],
    ["open", "none", "guides"],
    ["open", "guides", "none"],
    ["open", "paidTickets", "none"],
  ]), {
    raw: { asked: 1, quiet: 0, missed: 1, wrongTopic: 1, interrupted: 5 },
    reviewed: { asked: 1, quiet: 4, missed: 2, wrongTopic: 0, interrupted: 1 },
  });

  assert.deepEqual(compare("tour-pair", pair, count, [
    ["open", "assignedGuides", "assignedGuides"],
    ["yes", "assignedGuides", "assignedGuides"],
    ["onsite", "assignedGuides", "none"],
    ["one", "assignedGuides", "none"],
    ["both", "assignedGuides", "none"],
    ["deferred", "assignedGuides", "none"],
    ["open", "paidTickets", "assignedGuides"],
    ["yes", "none", "assignedGuides"],
    ["open", "assignedGuides", "none"],
    ["deferred", "none", "none"],
  ]), {
    raw: { asked: 2, quiet: 1, missed: 1, wrongTopic: 1, interrupted: 5 },
    reviewed: { asked: 2, quiet: 5, missed: 2, wrongTopic: 0, interrupted: 1 },
  });
  checkRoundTrip(saved, pair);
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) checkTour();
