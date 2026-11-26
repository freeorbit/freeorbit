import assert from "node:assert/strict";
import { test } from "node:test";

import { whyChips } from "./whyChips.ts";

// CMT-087, GM-43: a merged row names each part first, whatever sorts first.
test("a merged row shows each part, then the rest on More", () => {
  const seen = ["a.orbitfare.test", "b.orbitfare.test", "orbitfare.invalid", "orders@orbitfare.test"];
  const parts = ["orbitfare.test", "orbitfare.invalid"];
  assert.deepEqual(whyChips(seen, parts, false), { shown: parts, more: 3 });
  assert.deepEqual(whyChips(seen, parts, true).shown, [
    "orbitfare.test",
    "orbitfare.invalid",
    "a.orbitfare.test",
    "b.orbitfare.test",
    "orders@orbitfare.test",
  ]);
});

// GM-13: a row of its own shows its first web address.
test("a row of its own shows the first address", () => {
  assert.deepEqual(whyChips(["harbor.test", "a@harbor.test"], [], false), { shown: ["harbor.test"], more: 1 });
  assert.deepEqual(whyChips([], [], false), { shown: [], more: 0 });
});
