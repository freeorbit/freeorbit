import assert from "node:assert/strict";
import { test } from "node:test";

import { suggestedTag } from "./suggestedTag.ts";

test("a to do row tags its suggested task (GM-34)", () => {
  assert.equal(suggestedTag({ status: "todo", suggestedLabel: "Unsubscribe" }), "Unsubscribe suggested");
  assert.equal(suggestedTag({ status: "todo", suggestedLabel: "Change email" }), "Change email suggested");
});

test("a row with no suggestion, or another status, has no tag", () => {
  assert.equal(suggestedTag({ status: "todo", suggestedLabel: null }), null);
  assert.equal(suggestedTag({ status: "done", suggestedLabel: "Change email" }), null);
  assert.equal(suggestedTag({ status: "delete-account", suggestedLabel: "Unsubscribe" }), null);
});
