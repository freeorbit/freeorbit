import assert from "node:assert/strict";
import { test } from "node:test";

import type { TellSummary } from "@freeorbit/plugin-client";

import { tellStatus } from "./tellStatus.ts";

const summary = (picked: number, pending: number, byHand = false, nobody = false): TellSummary => ({
  nobody,
  picked,
  pending,
  byHand,
  oldAddress: null,
});

test("nothing loaded says nothing", () => {
  assert.equal(tellStatus(null), "");
});

test("the label follows the picks and the results", () => {
  assert.equal(tellStatus(summary(0, 0)), "Not started");
  assert.equal(tellStatus(summary(1, 1)), "1 picked");
  assert.equal(tellStatus(summary(3, 1)), "2 of 3 sent");
  assert.equal(tellStatus(summary(0, 0, false, true)), "Done");
  assert.equal(tellStatus(summary(2, 0, true)), "2 of 2 told");
});
