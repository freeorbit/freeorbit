import assert from "node:assert/strict";
import { test } from "node:test";

import { declarations, kindOf, rawPart } from "./theme-audit.mjs";

test("a raw amount is found, and a value of tokens only is not", () => {
  assert.equal(rawPart("border-radius", "50%"), "50%");
  assert.equal(rawPart("border", "1px solid var(--color-border)"), "1px solid var(--color-border)");
  assert.equal(rawPart("padding", "var(--space-2) var(--space-3)"), null);
  assert.equal(rawPart("margin", "0"), null);
  assert.equal(rawPart("font-weight", "600"), "600");
  assert.equal(rawPart("color", "var(--color-text)"), null);
  assert.equal(rawPart("background", "#fff"), "#fff");
});

test("each property falls in one kind of look value", () => {
  assert.equal(kindOf("border-top-left-radius"), "corners");
  assert.equal(kindOf("outline"), "borders");
  assert.equal(kindOf("row-gap"), "spacing");
  assert.equal(kindOf("display"), null);
  assert.deepEqual(declarations(".a { gap: 6px; }"), [{ selector: ".a", property: "gap", value: "6px" }]);
});
