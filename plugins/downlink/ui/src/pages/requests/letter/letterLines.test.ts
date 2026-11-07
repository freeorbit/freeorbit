import assert from "node:assert/strict";
import { test } from "node:test";

import { blanksLine } from "./letterLines.ts";

test("one blank is it, two are them, and the first word takes a capital (TEST-009)", () => {
  assert.equal(blanksLine(["your name"]), "Your name is still blank. You can send without it.");
  assert.equal(
    blanksLine(["the address you use with them", "your name"]),
    "The address you use with them and Your name are still blank. You can send without them.",
  );
});
