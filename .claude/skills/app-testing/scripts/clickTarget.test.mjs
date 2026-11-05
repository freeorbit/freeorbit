import assert from "node:assert/strict";
import { test } from "node:test";

import { clickTarget, groupName } from "./clickTarget.mjs";

test("a click can name the group its element sits in", () => {
  assert.deepEqual(clickTarget(["Sage"]), { label: "Sage", within: null });
  assert.deepEqual(clickTarget(["Sage", "in", "Scheme"]), { label: "Sage", within: "Scheme" });
  assert.deepEqual(clickTarget(["Log in"]), { label: "Log in", within: null }, "a label that holds the word in");
  assert.equal(groupName("Scheme: "), "scheme");
});
