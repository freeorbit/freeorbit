import assert from "node:assert/strict";
import { test } from "node:test";

import { hasGlass, hasSchemes, motionReduced, panelsNote, titleBarNote } from "./lookRules.ts";

test("motion is reduced by the switch, or by the system while it follows the system (APP-26.14)", () => {
  const rows: [Parameters<typeof motionReduced>[0], boolean, boolean][] = [
    ["system", false, false],
    ["system", true, true],
    ["reduce", false, true],
    ["reduce", true, true],
    ["full", false, false],
    ["full", true, false],
  ];
  for (const [choice, system, want] of rows) assert.equal(motionReduced(choice, system), want, `${choice}, system ${system}`);
});

test("only Breeze offers a choice of schemes (D-DS-165)", () => {
  assert.equal(hasSchemes("breeze"), true);
  assert.equal(hasSchemes("freeorbit"), false);
});

test("a title bar choice the window does not have yet waits for a restart (APP-39.14, D-DS-176)", () => {
  assert.equal(titleBarNote("own", false).waiting, false);
  assert.equal(titleBarNote("system", true).waiting, false);
  assert.deepEqual(titleBarNote("system", false), { waiting: true, note: "Applies when the app opens again." });
  assert.equal(titleBarNote("own", true).waiting, true);
  // Until the window says, nothing waits.
  assert.equal(titleBarNote("system", null).waiting, false);
});

test("where the system always frames the window, nothing waits for a restart (APP-39.15, D-DS-220)", () => {
  // macOS: the window is framed whatever was saved.
  assert.equal(titleBarNote("own", true, true).waiting, false);
  assert.equal(titleBarNote("system", true, true).waiting, false);
});

test("Solid panels says so on a look with no glass (APP-26.15, D-DS-214)", () => {
  assert.equal(hasGlass("freeorbit"), true);
  assert.equal(hasGlass("breeze"), false);
  assert.equal(panelsNote("freeorbit"), "Turns the sky and glass off: plain panels on a plain page.");
  assert.equal(panelsNote("breeze"), "Breeze has no glass, so its panels are solid already.");
});
