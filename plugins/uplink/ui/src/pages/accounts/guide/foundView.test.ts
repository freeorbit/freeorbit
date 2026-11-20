import assert from "node:assert/strict";
import { test } from "node:test";

import type { GuideTab } from "@freeorbit/plugin-client";

import { hasSwitch, opensOn, replaceKeptLine } from "./foundView.ts";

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

// UI-019, GM-38.13: replacing the user's guide promises a way back only when ours covers the tab.
test("the replace dialog promises our guide back only when there is one", () => {
  assert.match(replaceKeptLine(tab({ ours: "covered" })), /^Our guide stays/);
  assert.match(replaceKeptLine(tab({ ours: "none" })), /^We have no guide for it/);
  assert.match(replaceKeptLine(tab({ ours: "not-covered" })), /^We have no guide for it/);
});
