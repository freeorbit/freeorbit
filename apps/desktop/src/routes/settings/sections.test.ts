import assert from "node:assert/strict";
import { test } from "node:test";

import { SECTIONS, sectionOf } from "./sections.ts";

test("Settings' six sections, in order, and an unknown address opens General (APP-45)", () => {
  assert.deepEqual(
    SECTIONS.map((section) => section.label),
    ["General", "Appearance", "Assistant", "Data", "Updates", "About"],
  );
  assert.equal(sectionOf("assistant").label, "Assistant");
  assert.equal(sectionOf("nowhere").id, "general");
  assert.equal(sectionOf(undefined).id, "general");
});
