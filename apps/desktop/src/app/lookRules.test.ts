import assert from "node:assert/strict";
import { test } from "node:test";

import { hasSchemes, motionReduced } from "./lookRules.ts";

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
