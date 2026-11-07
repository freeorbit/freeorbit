import assert from "node:assert/strict";
import { test } from "node:test";

import { checkLooks, declarations, kindOf, rawPart } from "./theme-audit.mjs";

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

test("the check passes layout sizes and allowed values, and names the rest", () => {
  const result = {
    found: [
      { file: "a.css", selector: ".x", property: "width", value: "340px", kind: "sizes" },
      { file: "a.css", selector: ".x", property: "gap", value: "6px", kind: "spacing" },
      { file: "a.css", selector: ".y", property: "margin", value: "72px auto", kind: "spacing" },
    ],
  };
  assert.deepEqual(checkLooks(result, { "a.css .y margin": "layout" }), [
    "a.css: .x { gap: 6px } is a raw spacing value. Use a token (CS-THEME, docs/design/theming.md).",
  ]);
  assert.equal(rawPart("background", "var(--button-fill, linear-gradient(180deg, #fff, #000))"), null);
  assert.equal(rawPart("border", "var(--border-width) solid color-mix(in srgb, var(--color-info) 45%, var(--color-surface))"), null);
});
