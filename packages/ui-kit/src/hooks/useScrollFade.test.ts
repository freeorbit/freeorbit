import assert from "node:assert/strict";
import { test } from "node:test";

import { hasMoreBelow } from "./useScrollFade.ts";

test("a scroll area fades only while more is below its cut (D-DS-038)", () => {
  assert.equal(hasMoreBelow(0, 300, 800), true);
  assert.equal(hasMoreBelow(500, 300, 800), false, "scrolled to the end");
  assert.equal(hasMoreBelow(498, 300, 800), false, "within the rounding slack");
  assert.equal(hasMoreBelow(0, 300, 300), false, "nothing to scroll");
});
