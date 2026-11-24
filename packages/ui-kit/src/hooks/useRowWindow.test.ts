import assert from "node:assert/strict";
import { test } from "node:test";

import { scrollsDown, type BoxReading } from "./useRowWindow.ts";

const box = (overflowY: string, maxHeight: string, scrollHeight: number, clientHeight: number): BoxReading => ({
  overflowY,
  maxHeight,
  scrollHeight,
  clientHeight,
});

// TEST-058: which box a windowed list scrolls in decides whether its rows show
// at all, so each case of the rule is one row here.
test("a list scrolls in its own box, a capped or full box around it, never a sideways-only one", () => {
  const rows: [string, BoxReading, boolean, boolean][] = [
    ["the list's own box, scrolling, even before it is full", box("auto", "none", 0, 0), true, true],
    ["a box around it with a cap", box("auto", "300px", 200, 200), false, true],
    ["a box around it held by the layout, content past it", box("auto", "none", 2000, 470), false, true],
    ["a wide table's box: scrolls sideways only, nothing past it", box("auto", "none", 600, 600), false, false],
    ["a box that does not scroll", box("visible", "300px", 2000, 300), false, false],
    ["a box that always shows its scroll", box("scroll", "none", 300, 300), true, true],
  ];
  for (const [what, reading, own, expected] of rows) assert.equal(scrollsDown(reading, own), expected, what);
});
