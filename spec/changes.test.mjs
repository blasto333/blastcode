import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { test } from "node:test";
import { describeChanges } from "./changes.mjs";
const room = JSON.parse(readFileSync(new URL("./room.blastospec", import.meta.url)));
const shop = JSON.parse(readFileSync(new URL("./shop.blastospec", import.meta.url)));

test("review shows old and new examples without repeating free-form text", () => {
  const edit = structuredClone(room);
  edit.revision++;
  edit.purpose = "Untrusted purpose";
  edit.examples[0] = { id: "full", inputs: { guests: 5 }, expected: 0, rule: "Untrusted rule" };
  edit.examples[1].inputs.guests = 3;
  edit.examples[1].rule = "Untrusted rule";
  const changes = [
    "Changed revision from 1 to 2.",
    "Changed purpose text.",
    "Added full (guests=5 → 0).",
    "Removed start (guests=0 → 5).",
    "Changed example two from (guests=2 → 3) to (guests=3 → 3).",
    "Changed rule text for example two.",
  ];
  assert.deepEqual(describeChanges(room, edit), changes);
  edit.examples.reverse();
  assert.deepEqual(describeChanges(room, edit), changes);
});

test("key and case order stay quiet, an answer change stands out", () => {
  const edit = structuredClone(shop);
  edit.inputs = { pct: { max: 100, min: 0 }, cents: edit.inputs.cents };
  edit.examples.reverse();
  edit.examples[1].inputs = { pct: 20, cents: 500 };
  assert.deepEqual(describeChanges(shop, edit), []);
  edit.examples[1].expected = 401;
  assert.deepEqual(describeChanges(shop, edit), [
    "Changed example discount from (cents=500, pct=20 → 400) to (cents=500, pct=20 → 401).",
  ]);
});

test("operation, input names, limits and units matter even for matching answers", () => {
  const edit = structuredClone(room);
  edit.version = 2;
  edit.operation = "room.seats.v2";
  edit.inputs.guests.max--;
  edit.inputs.guests.unit = "guests";
  edit.output.unit = "seats";
  assert.deepEqual(describeChanges(room, edit), [
    "Changed version from 1 to 2.",
    "Changed operation from room.seats.v1 to room.seats.v2.",
    "Changed input guests from 0 through 5 to 0 through 4 guests.",
    "Changed output from 0 through 5 to 0 through 5 seats.",
  ]);
  edit.inputs = { constructor: { min: 0, max: 4, unit: "people" } };
  for (const row of edit.examples) row.inputs = { constructor: row.inputs.guests };
  assert.deepEqual(describeChanges(room, edit).slice(2, 4), [
    "Added input constructor (0 through 4 people).",
    "Removed input guests (0 through 5).",
  ]);
});
