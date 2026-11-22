import assert from "node:assert/strict";
import { test } from "node:test";

import { classesIn, lookProps, readFrame } from "./frame-check.mjs";

test("a stylesheet's classes leave out comments, addresses, and strings", () => {
  const css = '/* .gone */ .a.b > .c { mask: url("x.d") } .i-mail::after { content: ".e" }';
  assert.deepEqual([...classesIn(css)].sort(), ["a", "b", "c", "i-mail"]);
});

test("a look value is any property that is not layout or a custom property", () => {
  assert.deepEqual(lookProps("width: 10px; color: red; --swatch: #fff; margin-top: 0; border-color: blue"), ["color", "border-color"]);
});

test("a frame's unknown classes, inline look values, and style-block count", () => {
  const html = '<style>.mine { color: red; display: flex } .mine b { border: 0 }</style><p class="known mine other" style="width: 4px; opacity: 0.5">x</p>';
  const found = readFrame(html, new Set(["known"]));
  assert.deepEqual(found.unknown, ["other"]);
  assert.deepEqual(found.inline, ['opacity in style="width: 4px; opacity: 0.5"']);
  assert.equal(found.counted, 2);
});
