import assert from "node:assert/strict";
import { test } from "node:test";

import type { ListMatch, MyCompany } from "@freeorbit/plugin-client";

import { contactLine, countLine, matchLine, mineLine, monthYear } from "./companyLines.ts";
import { today } from "./today.ts";

const contact = (over: object) => ({ email: null, form: null, postal: null, ...over });

test("a company shows only the ways it has, and post only spells out the address (DR-03)", () => {
  assert.equal(contactLine(contact({ email: "dpo@a.example", form: "https://a.example" })), "dpo@a.example · web form");
  assert.equal(contactLine(contact({ form: "https://a.example" })), "web form");
  assert.equal(contactLine(contact({ postal: "Upstream Books\n12 Mill Lane\nLeeds" })), "Post only: Upstream Books, 12 Mill Lane, Leeds");
});

test("a search result gives its check date, and the reach note only when the list says so", () => {
  const match = (mayNotReach: boolean) =>
    ({ slug: "a", name: "A", contact: contact({ email: "a@a.example" }), checked: "2026-11-05", mayNotReach, onList: false }) as ListMatch;
  assert.equal(matchLine(match(false)), "a@a.example · checked Nov 2026");
  assert.match(matchLine(match(true)), /The law may not reach this company/);
  assert.equal(monthYear("2026-01-31"), "Jan 2026");
});

test("your list says where each company came from, and counts the ones you added (DR-04)", () => {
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
