import assert from "node:assert/strict";
import { test } from "node:test";

import { turnedOn } from "./motion.ts";

test("a mark moves only when its value turns on while shown, never on the first render (D-DS-170)", () => {
  assert.equal(turnedOn(undefined, true), false, "opened already done: still");
  assert.equal(turnedOn(false, true), true, "turned done while shown: moves");
  assert.equal(turnedOn(true, true), false, "stays done: still");
  assert.equal(turnedOn(true, false), false, "turned back: still");
});
