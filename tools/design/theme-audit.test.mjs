import assert from "node:assert/strict";
import { test } from "node:test";

import { checkLooks, checkSizes, declarations, kindOf, rawLength, rawPart, undefinedTokens, strayBreakpoints } from "./theme-audit.mjs";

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

test("a raw size fails in a ui-kit piece, and a page's count may not rise", () => {
  const size = (file, area, value) => ({ file, area, selector: ".x", property: "width", value, kind: "sizes" });
  const result = {
    found: [
      size("packages/ui-kit/src/a.css", "ui-kit", "22px"),
      size("packages/ui-kit/src/a.css", "ui-kit", "100%"),
      size("packages/ui-kit/src/b.css", "ui-kit", "var(--switch-width, 36px)"),
      size("plugins/uplink/a.css", "uplink", "340px"),
      size("plugins/uplink/b.css", "uplink", "min(420px, 80vw)"),
      size("docs/design/frames/shared/frame.css", "frames", "14px"),
    ],
  };
  assert.deepEqual(checkSizes(result, { sizes: { uplink: 2, frames: 1 } }), [
    "packages/ui-kit/src/a.css: .x { width: 22px } is a raw size in a ui-kit piece. Use a size token, or the piece's own with its default (docs/design/spacing.md).",
  ]);
  assert.match(checkSizes(result, { sizes: { uplink: 1, frames: 1 }, values: { "packages/ui-kit/src/a.css .x width": "why" } })[0], /^uplink: 2 raw sizes .* over the 1 counted/);
  assert.equal(rawLength("calc(var(--control-height) - 2 * var(--border-width))"), false);
});

test("a token read with no fallback must be defined, in a style or a component", () => {
  const sources = [
    { file: "a.css", text: ":root { --space-1: 4px; } .a { gap: var(--space-1); color: var(--color-missing); width: var(--own, 3px); height: var(--split-start); }" },
    { file: "a.tsx", text: 'const style = { ["--split-start" as string]: "10px" };' },
  ];
  assert.deepEqual(undefinedTokens(sources), [{ file: "a.css", token: "--color-missing" }]);
  assert.deepEqual(checkSizes({ found: [], undefinedTokens: undefinedTokens(sources) }, {}), ["a.css: reads --color-missing, which no file defines."]);
  assert.deepEqual(checkSizes({ found: [], undefinedTokens: undefinedTokens(sources) }, { tokens: { "--color-missing": "why" } }), []);
});

test("a width media query is the one breakpoint, and a container query is a piece's own", () => {
  const css = "@media (max-width: 1100px) {} @media (min-width: 1101px) {} @container detail (max-width: 480px) {} @media (max-width: 900px) {}";
  const problems = strayBreakpoints([{ file: "a.css", text: css }]);
  assert.equal(problems.length, 1);
  assert.match(problems[0], /max-width: 900px.*write 1100px/);
});

test("a width media query in the range form fails, whatever its value", () => {
  const problems = strayBreakpoints([{ file: "a.css", text: "@media (width <= 1100px) {} @media (600px < width) {} @media (prefers-reduced-motion: reduce) {}" }]);
  assert.equal(problems.length, 2);
  assert.match(problems[0], /range form; write max-width: 1100px/);
});
