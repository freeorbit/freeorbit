import assert from "node:assert/strict";
import { test } from "node:test";

import type { FindRow } from "@freeorbit/plugin-client";

import { capCents, checkRow, dollars, findRow, roundDollars, ticked } from "./guidesText.ts";

// D-GM-120: the range the backend sends, rounded to cents; outside is refused.
// GM-37.2: the cap the confirmation takes.
test("the cap takes the range it is sent, rounded to cents", () => {
  const range = { min: 10, max: 10_000 };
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
    assert.equal(capCents(typed, range), cents, typed);
  }
  assert.equal(roundDollars(range.min), "$0.10");
  assert.equal(roundDollars(range.max), "$100");
});

function row(estimateCents: number, isTicked: boolean, held: string | null = null): FindRow {
  return {
    organization: `o${estimateCents}`,
    name: "",
    category: "",
    categoryId: "",
    tasks: ["change-email", "other-emails"],
    labels: ["Change email", "Other emails"],
    why: "missing",
    estimateCents,
    ticked: isTicked,
    held,
    added: [],
    deleteOffered: false,
    deleteAsked: false,
    score: 0,
    onlyWrote: false,
    wroteTeam: false,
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

// GM-36.1, MOD-202: a Find new row's line says why from the reason the backend sends.
test("a find row's line says no guide or what is missing", () => {
  assert.equal(findRow({ ...row(5, false), why: "no-guide" }).line, "Change email, Other emails");
  // GM-36.11: mail I only wrote says why it was not ticked first.
  assert.equal(findRow({ ...row(5, false), why: "no-guide", onlyWrote: true }).line, "Change email, Other emails · only mail you wrote, so not ticked first");
  // D-GM-201: mail to a team address says so.
  assert.equal(findRow({ ...row(5, false), why: "no-guide", wroteTeam: true }).line, "Change email, Other emails · you wrote to their team");
  const added = { ...row(5, false), added: [{ id: "own-1", name: "Close shop" }] };
  assert.equal(findRow(added).line, "Missing Change email, Other emails, Close shop");
  assert.equal(findRow(row(5, false, "Skipped")).line, "Skipped · not listed for fetching");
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
      { task: "change-email", label: "Change email", which: "ours", why },
      { task: "other-emails", label: "Other emails", which: "ours", why },
    ],
    estimateCents: 5,
    ticked: true,
    held: null,
  });
  assert.equal(row.line, `Change email, Other emails: ${why}`);
  assert.deepEqual(row.tasks, ["change-email", "other-emails"]);
  assert.deepEqual(row.taskNames, ["Change email", "Other emails"]);
});
