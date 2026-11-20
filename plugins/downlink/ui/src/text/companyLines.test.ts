import assert from "node:assert/strict";
import { test } from "node:test";

import type { Handover, ListMatch, MyCompany } from "@freeorbit/plugin-client";

import { addLabel, arrivedDetail, arrivedTitle, contactLine, countLine, matchLine, mineLine, savedNote, uplinkGroups, uplinkLine } from "./companyLines.ts";
import { today } from "./today.ts";

const contact = (over: object) => ({ email: null, form: null, postal: null, ...over });

test("a company shows only the ways it has, and post only spells out the address (DR-03)", () => {
  // DR-03.1
  assert.equal(contactLine(contact({ email: "dpo@a.example", form: "https://a.example" })), "dpo@a.example · web form");
  assert.equal(contactLine(contact({ form: "https://a.example" })), "web form");
  assert.equal(contactLine(contact({ postal: "Upstream Books\n12 Mill Lane\nLeeds" })), "Post only: Upstream Books, 12 Mill Lane, Leeds");
});

test("a search result gives its check date, and the reach note only when the list says so", () => {
  // DR-03.1
  const match = (mayNotReach: boolean) =>
    ({ slug: "a", name: "A", contact: contact({ email: "a@a.example" }), checked: "2026-11-05", mayNotReach, onList: false }) as ListMatch;
  assert.equal(matchLine(match(false)), "a@a.example · checked Nov 2026");
  assert.match(matchLine(match(true)), /The law may not reach this company/);
});

test("your list says where each company came from, and counts the ones you added (DR-04)", () => {
  // DR-04.1
  const mine = (origin: string, checked: string | null) =>
    ({ id: 1, name: "A", contact: contact({ email: "a@a.example" }), origin, checked }) as MyCompany;
  assert.equal(mineLine(mine("own", null)), "a@a.example · added by you");
  assert.equal(mineLine(mine("list", "2026-09-01")), "a@a.example · from the list, checked Sep 2026");
  assert.equal(countLine([mine("own", null), mine("list", null)]), "2 on your list · 1 added by you");
  assert.equal(countLine([]), "0 on your list");
});

test("today is the local calendar day", () => {
  assert.equal(today(new Date(2026, 0, 5, 23, 59)), "2026-01-05");
});

test("companies from Uplink split into matched and needing a contact, with their domains (DR-05)", () => {
  const company = (id: number, origin: string, checked: string | null, email: string | null, domains: string[]) =>
    ({ id, name: `C${id}`, contact: contact({ email }), origin, checked, domains, matched: checked !== null, editable: checked === null }) as MyCompany;
  const matched = company(1, "uplink", "2026-11-05", "privacy@brightcart.example", ["brightcart.example"]);
  const lumen = company(2, "uplink", null, null, []);
  const own = company(3, "own", null, "a@a.example", []);
  const groups = uplinkGroups([matched, lumen, own]);
  assert.deepEqual(
    [groups.matched, groups.needContact, groups.rest].map((group) => group.map((c) => c.id)),
    [[1], [2], [3]],
  );
  assert.equal(uplinkLine(matched), "brightcart.example · privacy@brightcart.example");
  assert.equal(uplinkLine(lumen), "No domain · not in the company list");
});

test("the hand-over line says how many came, when, and how many were here already", () => {
  const handover: Handover = { received: "2026-11-04", sent: 11, added: 9, already: 2 };
  assert.equal(arrivedTitle(handover), "11 services arrived from Uplink");
  assert.equal(arrivedDetail(handover), "4 Nov 2026 · names and domains only · 2 were already here");
  assert.equal(arrivedDetail({ ...handover, added: 11, already: 0 }), "4 Nov 2026 · names and domains only");
  // DR-05: a service removed before is left out, and the line says so.
  assert.equal(
    arrivedDetail({ ...handover, added: 8, already: 2 }),
    "4 Nov 2026 · names and domains only · 2 were already here · 1 you removed before was left out",
  );
});

test("saving a company says whether it was there, matched to the list, or new (DR-04, MOD-245)", () => {
  assert.equal(savedNote("Acme", true, null), "Acme is already on your list.");
  assert.equal(savedNote("Acme", false, "Acme Ltd"), "Saved Acme. It is Acme Ltd in the list, so it uses that entry, with the contact you typed.");
  assert.equal(savedNote("Acme", false, null), "Saved Acme.");
});

test("the add button counts what is picked (DR-03)", () => {
  assert.equal(addLabel(0), "Add companies");
  assert.equal(addLabel(1), "Add 1 company");
  assert.equal(addLabel(1200), "Add 1,200 companies");
});
