import assert from "node:assert/strict";
import { test } from "node:test";

import { checkLine, draftFor } from "./reword.ts";

test("a letter that keeps everything says so (DR-20)", () => {
  assert.deepEqual(checkLine({ missing: [], noDeadline: null }), {
    ok: true,
    text: "Still names what you chose and the deadline.",
  });
});

test("a letter that drops a right or the deadline names what it lost (DR-20, DS-DR-16 A5 and A6)", () => {
  assert.deepEqual(checkLine({ missing: ["Delete my data"], noDeadline: null }), {
    ok: false,
    text: "It no longer names what you chose: “Delete my data”.",
  });
  assert.equal(
    checkLine({ missing: ["A copy of my data", "Delete my data"], noDeadline: "4 December 2026" }).text,
    "It no longer names what you chose: “A copy of my data” and “Delete my data”. It no longer names the deadline, 4 December 2026.",
  );
});

test("only a reword of this request's letter is shown on it", () => {
  const draft = { running: false, subject: "12/2026-05-14", asked: "Friendlier", text: "Hi", problem: null };
  assert.equal(draftFor(draft, 12), draft);
  assert.equal(draftFor(draft, 1), null);
  assert.equal(draftFor({ ...draft, subject: "112/2026-05-14" }, 12), null);
  // A draft with no words from the user is not a reword.
  assert.equal(draftFor({ ...draft, asked: null }, 12), null);
  assert.equal(draftFor(null, 12), null);
});
