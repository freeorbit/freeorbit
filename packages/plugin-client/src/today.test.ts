import assert from "node:assert/strict";
import { test } from "node:test";

import { today } from "./today.ts";

test("today is the local calendar day, unless a test run fixed one", () => {
  // R-DR-20
  assert.equal(today(new Date(2026, 10, 5, 23, 30)), "2026-11-05");
  const page = globalThis as { __FREEORBIT_TODAY__?: unknown };
  page.__FREEORBIT_TODAY__ = "2026-05-14";
  try {
    assert.equal(today(), "2026-05-14");
    assert.equal(
      today(new Date(2026, 10, 5)),
      "2026-11-05",
      "a given date wins",
    );
    page.__FREEORBIT_TODAY__ = "14 May";
    assert.match(today(), /^\d{4}-\d{2}-\d{2}$/);
    assert.notEqual(today(), "14 May");
  } finally {
    delete page.__FREEORBIT_TODAY__;
  }
});
