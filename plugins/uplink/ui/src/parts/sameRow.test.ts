import assert from "node:assert/strict";
import { test } from "node:test";

import { sameRow } from "./sameRow.ts";

// TEST-047: a re-read row with the same values is the same row; any changed
// field, a field added, or a list item changed is not.
test("rows compare by every field, lists item by item", () => {
  const row = { name: "Ada Lane", email: "ada@example.test", picked: true, outcome: null, tasks: ["change-email"] };
  assert.ok(sameRow(row, { ...row, tasks: ["change-email"] }));
  assert.ok(!sameRow(row, { ...row, picked: false }));
  assert.ok(!sameRow(row, { ...row, message: "new" }));
  assert.ok(!sameRow(row, { ...row, tasks: ["delete"] }));
});

// PERF-059: a row's list of objects, such as its added tasks, compares field
// by field, so a re-read row with the same tasks is the same row.
test("lists of objects compare field by field", () => {
  const row = { name: "Northbank", added: [{ id: "own-1", name: "Close my card" }] };
  assert.ok(sameRow(row, { ...row, added: [{ id: "own-1", name: "Close my card" }] }));
  assert.ok(!sameRow(row, { ...row, added: [{ id: "own-1", name: "Close the card" }] }));
  assert.ok(!sameRow(row, { ...row, added: [] }));
});
