import assert from "node:assert/strict";
import { test } from "node:test";

import { busyClick } from "./busyClick.ts";

test("a busy button's click runs nothing and stops a form's submit (MOD-280)", () => {
  let ran = 0;
  let stopped = 0;
  const event = { preventDefault: () => stopped++ };
  const onClick = () => ran++;

  busyClick(false, onClick)?.(event);
  assert.deepEqual([ran, stopped], [1, 0]);

  busyClick(true, onClick)?.(event);
  assert.deepEqual([ran, stopped], [1, 1]);

  assert.equal(busyClick(false, undefined), undefined);
});
