import assert from "node:assert/strict";
import { test } from "node:test";

import { closesTip, tipSpot } from "./tipSpot.ts";

const window = { width: 1280, height: 800 };

test("a piece in the left half lines its tip up with its left edge, above it", () => {
  assert.deepEqual(tipSpot({ left: 100, right: 140, top: 300, bottom: 320 }, window, "above"), {
    left: 100,
    right: "auto",
    top: "auto",
    bottom: "calc(500px + var(--space-1))",
  });
});

test("a piece in the right half lines its tip up with its right edge, so it stays in view", () => {
  assert.deepEqual(tipSpot({ left: 1200, right: 1240, top: 300, bottom: 320 }, window, "above"), {
    left: "auto",
    right: 40,
    top: "auto",
    bottom: "calc(500px + var(--space-1))",
  });
});

test("below puts the tip under the piece", () => {
  const spot = tipSpot({ left: 100, right: 140, top: 10, bottom: 30 }, window, "below");
  assert.equal(spot.top, "calc(30px + var(--space-1))");
  assert.equal(spot.bottom, "auto");
});

test("the middle of the window still counts as the left half", () => {
  assert.equal(tipSpot({ left: 640, right: 700, top: 300, bottom: 320 }, window, "above").left, 640);
});

test("Escape closes a shown tip, and other keys do not", () => {
  assert.equal(closesTip("Escape"), true);
  assert.equal(closesTip("Enter"), false);
});
