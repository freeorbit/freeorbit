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
