import assert from "node:assert/strict";
import { test } from "node:test";

import type { RequestRow, Residence } from "@freeorbit/plugin-client";

import { blocks, blockStatuses, blockSteps, more, soonShown, suggest } from "./overviewParts.ts";

const lives = { country: "NL", countryName: "Netherlands" } as Residence;
const row = (name: string, over: object) =>
  ({ company: { id: 1, name }, request: 1, rights: [], asked: [], byHand: false, sentOn: null, due: null, status: "not-sent", lateDays: null, letterReady: false, ...over }) as unknown as RequestRow;

// The backend offers a reminder and a complaint on a late request (MOD-069).
const late = (name: string, days: number) => row(name, { sentOn: "2026-09-29", due: "2026-10-29", status: "sent", lateDays: days, canRemind: true, canComplain: true });
const due = (name: string, on: string) => row(name, { sentOn: "2026-10-09", due: on, status: "sent" });

test("a late request's button names its follow-up: remind, then complain after the law's wait (DR-12, DR-13)", () => {
  const reminded = late("Brightcart", 20);
  Object.assign(reminded, { remindedOn: "2026-10-30", complainFrom: "2026-11-13", canRemind: false });
  assert.equal(suggest(lives, [reminded], "2026-11-05").action, "Open Brightcart");
  assert.equal(suggest(lives, [reminded], "2026-11-13").action, "Complain about Brightcart");
  Object.assign(reminded, { complainedOn: "2026-11-13", canComplain: false });
  assert.equal(suggest(lives, [reminded], "2026-11-20").action, "Open Brightcart");
});

test("the suggestion is where you live, then late, then due soon, then not sent, then another company (DR-01)", () => {
  // DR-01.9, DR-01.4
  assert.equal(suggest(null, [], "2026-11-05").action, "Say where you live");
  assert.equal(suggest(lives, [], "2026-11-05").action, "Pick companies");
  const all = [row("Streamly", {}), due("Halcyon Gym", "2026-11-09"), late("Brightcart", 6), late("Quillfeed", 2)];
  assert.deepEqual([suggest(lives, all, "2026-11-05").action, suggest(lives, all, "2026-11-05").block], ["Remind Brightcart", "follow"]);
  assert.equal(suggest(lives, all.slice(0, 2), "2026-11-05").action, "Open Halcyon Gym");
  // DR-01 puts the earliest due before a request not sent.
  assert.equal(suggest(lives, [row("Streamly", {}), due("Parcelwise", "2027-01-05")], "2026-11-05").action, "Open Parcelwise");
  assert.equal(suggest(lives, [row("Streamly", {})], "2026-11-05").action, "Finish Streamly");
  // The earliest due is suggested however far off, not only within seven days (DR-01).
  assert.deepEqual(
    [suggest(lives, [due("Parcelwise", "2027-01-05")], "2026-11-05").action, suggest(lives, [due("Parcelwise", "2027-01-05")], "2026-11-05").block],
    ["Open Parcelwise", "wait"],
  );
  assert.equal(suggest(lives, [row("Orbit", { sentOn: "2026-10-01", status: "refused" })], "2026-11-05").block, "prepare");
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
    ["Not sent", "Not sent"],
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

// A long late list keeps the overview short: five rows, then the rest by count (Q-115).
test("late and due soon shows five rows, then how many more", () => {
  const many = Array.from({ length: 7 }, (_, n) => row(`C${n}`, { lateDays: 10 - n }));
  const { shown, rest } = soonShown(many);
  assert.equal(shown.length, 5);
  assert.equal(rest, "2 more in Requests");
  assert.equal(soonShown(many.slice(0, 5)).rest, undefined);
});
