import assert from "node:assert/strict";
import { test } from "node:test";

import type { GuideTab } from "@freeorbit/plugin-client";

import { hasSwitch, opensOn } from "./foundView.ts";

function tab(parts: Partial<GuideTab>): GuideTab {
  return {
    id: "change-email",
    label: "Change email",
    added: false,
    suggested: false,
    ours: "none",
    shipped: [],
    shippedSources: [],
    checked: null,
    own: null,
    oursUpdated: false,
    found: null,
    flag: null,
    ...parts,
  } as GuideTab;
}

const found = (newerThanOurs: boolean) =>
  ({ sections: [], sources: [], found: "2026-11-13", checked: null, newerThanOurs }) as GuideTab["found"];

// GM-38.3, GM-38.4, GM-38.9: mine first, then found while newer than ours, then ours.
test("a tab opens on mine, then a newer found guide, then ours", () => {
  const own = { kind: "note", note: "Mine." } as GuideTab["own"];
  assert.equal(opensOn(tab({ own, ours: "covered", found: found(true) })), "mine");
  assert.equal(opensOn(tab({ ours: "covered", found: found(true) })), "found");
  assert.equal(opensOn(tab({ ours: "covered", found: found(false) })), "ours");
  assert.equal(opensOn(tab({ found: found(false) })), "found");
  assert.equal(opensOn(tab({})), null);
  assert.equal(hasSwitch(tab({ ours: "covered", found: found(false) })), true);
  assert.equal(hasSwitch(tab({ found: found(false) })), false);
});
