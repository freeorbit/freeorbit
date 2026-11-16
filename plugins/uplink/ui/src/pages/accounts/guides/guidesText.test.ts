import assert from "node:assert/strict";
import { test } from "node:test";

import type { FindRow } from "@freeorbit/plugin-client";

import { capCents, checkRow, dollars, findRow, ticked } from "./guidesText.ts";

// D-GM-120: $0.10 to $100, rounded to cents; outside is refused.
// GM-37.2: the cap the confirmation takes.
test("the cap takes ten cents to a hundred dollars, rounded to cents", () => {
  for (const [typed, cents] of [
    ["$5.00", 500],
    ["5", 500],
    ["0.10", 10],
    ["100", 10_000],
    ["2.345", 235],
    ["0.09", null],
    ["0.004", null],
    ["100.01", null],
    ["five", null],
    ["", null],
  ] as const) {
    assert.equal(capCents(typed), cents, typed);
  }
});

function row(estimateCents: number, isTicked: boolean, held: string | null = null): FindRow {
  return {
    organization: `o${estimateCents}`,
    name: "",
    category: "",
    categoryId: "",
    tasks: ["change-email", "other-emails"],
    why: "",
    estimateCents,
    ticked: isTicked,
    held,
    added: [],
    deleteOffered: false,
    deleteAsked: false,
  };
}

// GM-36.6: the total counts the ticked rows only.
// GM-37.2: the estimated total the confirmation shows.
// UI-014: guides counts each ticked service's tasks.
test("the total counts ticked rows that are not held", () => {
  assert.deepEqual(ticked([row(6, true), row(8, false), row(8, true), row(9, true, "Marked done")].map(findRow)), {
    count: 2,
    guides: 4,
    cents: 14,
  });
  assert.equal(dollars(93), "$0.93");
});

// GM-39.1: a Check existing row says which guide and why, once per reason.
test("a check row names its tasks when they share a reason", () => {
  const why = "Ours, checked Nov 2026 · older than 12 months";
  const row = checkRow({
    organization: "facebook.com",
    name: "Facebook",
    category: "Social",
    categoryId: "social",
    tasks: [
      { task: "change-email", which: "ours", why },
      { task: "other-emails", which: "ours", why },
    ],
    estimateCents: 5,
    ticked: true,
    held: null,
  });
  assert.equal(row.line, `Change email, Other emails: ${why}`);
  assert.deepEqual(row.tasks, ["change-email", "other-emails"]);
});
