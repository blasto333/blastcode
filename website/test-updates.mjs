import assert from "node:assert/strict";
import { prepareUpdates } from "./updates.mjs";

const text = { topic: "Language", title: "A < B & C", summary: "Read \"café\".", pr: 42 };
const entry = through => ({ through, ...text });
const latest = entry("2026-12-20T21:10:17Z");
const prepare = (...rows) => prepareUpdates(JSON.stringify(rows));

assert.deepEqual(prepare(latest), [{
  day: "2026-12-20", label: "December 20, 2026", rfc: "Sun, 20 Dec 2026 21:10:17 GMT", ...text,
}]);
// Midnight moves from 05:00 UTC to 04:00 UTC after the spring time change.
assert.deepEqual(prepare(
  entry("2026-03-09T04:00:00Z"), entry("2026-03-09T03:59:59Z"), entry("2026-03-08T04:00:00Z"),
).map(update => update.day), ["2026-03-09", "2026-03-08", "2026-03-07"]);
assert.equal(prepare(entry("2024-03-01T04:59:59Z"))[0].label, "February 29, 2024");
assert.throws(() => prepare(latest, latest), /earlier New York day/);
assert.throws(() => prepare(entry("2026-12-21T04:59:59Z"), latest), /earlier New York day/);
assert.throws(() => prepare(entry("2026-11-01T06:30:00Z"), entry("2026-11-01T05:30:00Z")), /earlier New York day/);
assert.throws(() => prepare(entry("2026-12-19T20:00:00Z"), latest), /earlier New York day/);

for (const source of [[], "{", "{}", "[]", "[null]", "[{}]"]) assert.throws(() => prepareUpdates(source));
assert.throws(() => prepare({ ...latest, url: "https://example.com" }), /exactly/);
for (const through of [
  null, { toString: 0 }, "2026-02-29T12:00:00Z", "2026-13-01T12:00:00Z", "2026-12-20T24:00:00Z",
  "2026-12-20", "2026-12-20T21:10:17.000Z", "2026-12-20T21:10:17+00:00",
]) {
  assert.throws(() => prepare(entry(through)), /UTC cutoff/);
}
assert.throws(() => prepare(entry("0001-01-01T00:00:00Z")), /calendar year/);
for (const pr of [0, -1, 1.5, 2147483648, "42"]) assert.throws(() => prepare({ ...latest, pr }), /PR number/);
for (const title of [null, "", "  ", "bad\nline", "a\u0000b", "a\u007fb", "a\u202eb", "\ud800", "\ufffe", "\uffff"]) {
  assert.throws(() => prepare({ ...latest, title }), /title/);
}
for (const [key, limit] of [["topic", 36], ["title", 96], ["summary", 460]]) {
  const value = "🌍".repeat(limit);
  assert.equal(prepare({ ...latest, [key]: value })[0][key], value);
  assert.throws(() => prepare({ ...latest, [key]: value + "a" }), /single-line/);
}
