import assert from "node:assert/strict";
import { test } from "node:test";

import type { RequestRow, Residence } from "@freeorbit/plugin-client";

import { blocks, blockStatuses, blockSteps, more, suggest } from "./overviewParts.ts";

const lives = { country: "NL", countryName: "Netherlands" } as Residence;
const row = (name: string, over: object) =>
  ({ company: { id: 1, name }, request: 1, rights: [], asked: [], byHand: false, sentOn: null, due: null, status: "not-sent", lateDays: null, letterReady: false, ...over }) as unknown as RequestRow;

const late = (name: string, days: number) => row(name, { sentOn: "2026-09-29", due: "2026-10-29", status: "sent", lateDays: days });
const due = (name: string, on: string) => row(name, { sentOn: "2026-10-09", due: on, status: "sent" });

test("the suggestion is where you live, then late, then due soon, then not sent, then another company (DR-01)", () => {
  assert.equal(suggest(null, [], "2026-11-04").action, "Say where you live");
  assert.equal(suggest(lives, [], "2026-11-04").action, "Pick companies");
  const all = [row("Streamly", {}), due("Halcyon Gym", "2026-11-09"), late("Brightcart", 6), late("Quillfeed", 2)];
  assert.deepEqual([suggest(lives, all, "2026-11-04").action, suggest(lives, all, "2026-11-04").block], ["Open Brightcart", "follow"]);
  assert.equal(suggest(lives, all.slice(0, 2), "2026-11-04").action, "Open Halcyon Gym");
  assert.equal(suggest(lives, [row("Streamly", {}), due("Parcelwise", "2027-01-05")], "2026-11-04").action, "Finish Streamly");
  assert.equal(suggest(lives, [due("Parcelwise", "2027-01-05")], "2026-11-04").action, "Pick another company");
});

test("a late request counts in Follow up, whatever its status, and Wait is in due order", () => {
  const out = blocks([due("Northwind Air", "2026-11-18"), late("Brightcart", 6), due("Halcyon Gym", "2026-11-09"), row("Streamly", {})]);
  assert.deepEqual(out.follow.map((item) => item.company.name), ["Brightcart"]);
  assert.deepEqual(out.wait.map((item) => item.company.name), ["Halcyon Gym", "Northwind Air"]);
  assert.equal(out.ask.length, 1);
});

test("block steps and statuses use the list's own words, so the two pages agree (MOD-061)", () => {
  const all = [row("Streamly", { request: null }), row("Hearthome", { letterReady: true }), late("Brightcart", 6), due("Halcyon Gym", "2026-11-09")];
  const { ask } = blocks(all);
  assert.deepEqual(
    blockSteps(ask).map((step) => step.status),
    ["Not sent", "Letter ready"],
  );
  const status = blockStatuses(lives, all);
  assert.deepEqual(
    [status.prepare.text, status.ask.text, status.wait.text, status.follow.text],
    ["Done", "2 not sent", "1 waiting", "1 need you"],
  );
  assert.equal(blockStatuses(null, []).prepare.text, "Not started");
  assert.equal(more(all, "due later"), "1 more due later");
  assert.equal(more(all.slice(0, 3), "due later"), undefined);
});
