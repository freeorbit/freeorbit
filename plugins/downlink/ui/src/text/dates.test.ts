import assert from "node:assert/strict";
import { test } from "node:test";

import { dayMonth, monthYear, shortDate } from "./dates.ts";

test("each date format has one name, built on ui-kit's short date (MOD-081)", () => {
  assert.equal(shortDate("2026-11-04"), "4 Nov 2026");
  assert.equal(dayMonth("2026-11-04"), "4 Nov");
  assert.equal(dayMonth("2026-01-31"), "31 Jan");
  assert.equal(monthYear("2026-01-31"), "Jan 2026");
  assert.equal(monthYear("2026-12-01"), "Dec 2026");
});
