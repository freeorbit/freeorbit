import assert from "node:assert/strict";
import { test } from "node:test";

import { monthWeeks, readDay, showDay } from "./dayText.ts";

test("a day is read day first in each way it may be typed", () => {
  assert.equal(readDay("18 Oct 2026"), "2026-10-18");
  assert.equal(readDay("18 october 2026"), "2026-10-18");
  assert.equal(readDay(" 2026-10-18 "), "2026-10-18");
  assert.equal(readDay("4/3/2026"), "2026-03-04");
  assert.equal(readDay("04.03.2026"), "2026-03-04");
});

test("a day that is not one is refused", () => {
  for (const text of ["", "31 Feb 2026", "18 Foo 2026", "2026-13-01", "10/18/2026", "18 Oct 26"]) {
    assert.equal(readDay(text), null, text);
  }
});

test("a day is shown as 18 Oct 2026", () => {
  assert.equal(showDay("2026-10-18"), "18 Oct 2026");
  assert.equal(showDay(""), "");
});

test("a month's weeks start on Monday", () => {
  const weeks = monthWeeks(2026, 10);
  assert.deepEqual(weeks[0], [null, null, null, "2026-10-01", "2026-10-02", "2026-10-03", "2026-10-04"]);
  assert.equal(weeks.flat().filter(Boolean).length, 31);
  assert.ok(weeks.every((week) => week.length === 7));
});
