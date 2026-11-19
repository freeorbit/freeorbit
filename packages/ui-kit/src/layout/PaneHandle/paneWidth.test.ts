import assert from "node:assert/strict";
import { test } from "node:test";

import { ASSISTANT_LIMITS, fitWidth, keyWidth, LIST_LIMITS, readWidth, type WidthStore, widest, writeWidth } from "./paneWidth.ts";

function memoryStore(): WidthStore & { items: Map<string, string> } {
  const items = new Map<string, string>();
  return {
    items,
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => void items.set(key, value),
    removeItem: (key) => void items.delete(key),
  };
}

test("a list stays 240 to 600 wide and leaves the item 480 (APP-25.8, D-DS-043)", () => {
  assert.equal(fitWidth(100, LIST_LIMITS, 1200), 240);
  assert.equal(fitWidth(900, LIST_LIMITS, 1200), 600);
  assert.equal(fitWidth(400, LIST_LIMITS, 1200), 400);
  assert.equal(fitWidth(500, LIST_LIMITS, 800), 320, "the item keeps 480 of 800");
  assert.equal(fitWidth(500, LIST_LIMITS, 600), 240, "too little room: the list keeps its minimum");
  assert.equal(widest(ASSISTANT_LIMITS, 1060), 340, "at 1280 wide the page keeps 720 (D-DS-044)");
  assert.equal(widest(ASSISTANT_LIMITS, 1700), 600);
  assert.equal(fitWidth(200, ASSISTANT_LIMITS, 1060), 280);
});

test("arrows move the edge the way they point, Home and End go to the limits, Enter resets (APP-25.9)", () => {
  assert.equal(keyWidth("ArrowRight", false, 340, LIST_LIMITS, 1200, "end"), 356);
  assert.equal(keyWidth("ArrowLeft", true, 340, LIST_LIMITS, 1200, "end"), 276);
  assert.equal(keyWidth("ArrowLeft", false, 340, ASSISTANT_LIMITS, 1200, "start"), 356, "left widens a panel on the right");
  assert.equal(keyWidth("ArrowLeft", true, 250, LIST_LIMITS, 1200, "end"), 240, "never past the minimum");
  assert.equal(keyWidth("Home", false, 340, LIST_LIMITS, 1200, "end"), 240);
  assert.equal(keyWidth("End", false, 340, LIST_LIMITS, 1000, "end"), 520);
  assert.equal(keyWidth("Enter", false, 340, LIST_LIMITS, 1200, "end"), "reset");
  assert.equal(keyWidth("Tab", false, 340, LIST_LIMITS, 1200, "end"), null);
});

test("a width is kept per screen and forgotten on reset (APP-25.9)", () => {
  const store = memoryStore();
  assert.equal(readWidth(store, "uplink.checklist"), null);
  writeWidth(store, "uplink.checklist", 412.4);
  assert.equal(readWidth(store, "uplink.checklist"), 412);
  assert.equal(readWidth(store, "app.catalog"), null, "another screen keeps its own");
  writeWidth(store, "uplink.checklist", null);
  assert.equal(readWidth(store, "uplink.checklist"), null);
});

test("a broken or refusing store loses only the width", () => {
  const store = memoryStore();
  store.items.set("freeorbit.pane.app.catalog", "wide");
  assert.equal(readWidth(store, "app.catalog"), null);
  const refusing: WidthStore = {
    getItem: () => {
      throw new Error("denied");
    },
    setItem: () => {
      throw new Error("full");
    },
    removeItem: () => {
      throw new Error("denied");
    },
  };
  assert.equal(readWidth(refusing, "app.catalog"), null);
  assert.doesNotThrow(() => writeWidth(refusing, "app.catalog", 300));
  assert.equal(readWidth(undefined, "app.catalog"), null);
});
