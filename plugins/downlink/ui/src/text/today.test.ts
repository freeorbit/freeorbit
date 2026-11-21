import assert from "node:assert/strict";
import { test } from "node:test";

import { today } from "./today.ts";

test("today is the local calendar day", () => {
  assert.equal(today(new Date(2026, 0, 5, 23, 59)), "2026-01-05");
});
