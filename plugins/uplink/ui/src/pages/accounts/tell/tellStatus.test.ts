import assert from "node:assert/strict";
import { test } from "node:test";

import type { Tell } from "@freeorbit/plugin-client";

import { tellStatus } from "./tellStatus.ts";

const person = (picked: boolean, outcome: string | null) => ({ picked, outcome });
const tell = (people: unknown[], pending = 0, nobody = false) => ({ people, pending, nobody }) as unknown as Tell;

test("nothing loaded says nothing", () => {
  assert.equal(tellStatus(null), "");
});

test("the label follows the picks and the results", () => {
  assert.equal(tellStatus(tell([])), "Not started");
  assert.equal(tellStatus(tell([person(true, null), person(false, null)], 1)), "1 picked");
  assert.equal(tellStatus(tell([person(true, "sent"), person(true, "told"), person(true, "failed")], 1)), "2 of 3 sent");
  assert.equal(tellStatus(tell([], 0, true)), "Done");
  assert.equal(tellStatus(tell([person(true, "told"), person(true, "told")], 0)), "2 of 2 told");
});
