import assert from "node:assert/strict";
import { test } from "node:test";

import type { RequestRow } from "@freeorbit/plugin-client";

import { companiesLine, groupRows, headerLine } from "./rows.ts";

const company = (id: number, name: string) => ({ id, name, contact: { email: "a@a.example", form: null, postal: null }, origin: "own", checked: null });
const row = (over: object) =>
  ({ company: company(1, "Streamly"), request: null, rights: [], asked: [], byHand: false, sentOn: null, due: null, status: "not-sent", lateDays: null, letterReady: false, ...over }) as RequestRow;

test("a sent request sits in Wait with its due date, the rest in Ask (DR-06, DR-08)", () => {
  // C-DR-139
  const groups = groupRows([
    row({}),
    row({ request: 2, asked: ["A copy of my data"], letterReady: true }),
    row({ request: 3, asked: ["Delete my data"], sentOn: "2026-11-04", due: "2026-12-04", status: "sent" }),
    row({ request: 4, asked: ["A copy of my data"], sentOn: "2026-11-04", byHand: true, status: "sent" }),
  ]);
  assert.deepEqual(groups.map((group) => group.id), ["wait", "ask"]);
  assert.deepEqual(groups[0].rows.map((item) => item.status), ["Due 4 Dec", "Sent"]);
  assert.deepEqual(groups[1].rows.map((item) => [item.detail, item.status]), [
    ["Not started", "Not sent"],
    ["A copy of my data", "Not sent"],
  ]);
  assert.equal(groups[1].rows[0].key, "company-1");
});

test("late and answered requests go to Follow up, and the header counts late, due soon, and not sent (DR-01)", () => {
  const rows = [
    row({ request: 1, sentOn: "2026-09-29", due: "2026-10-29", status: "sent", lateDays: 6 }),
    row({ request: 2, sentOn: "2026-10-01", due: "2026-11-01", status: "answered-in-part" }),
    row({ request: 3, sentOn: "2026-10-09", due: "2026-11-09", status: "sent" }),
    row({ request: 4, sentOn: "2026-10-20", status: "waiting-on-id" }),
    row({}),
  ];
  const groups = groupRows(rows);
  assert.deepEqual(groups.map((group) => [group.id, group.rows.length]), [["follow", 2], ["wait", 2], ["ask", 1]]);
  assert.equal(groups[0].rows[0].status, "Late 6 days");
  assert.equal(headerLine(rows, "2026-11-04"), "1 late · 1 to follow up · 1 due in 7 days · 1 not sent");
  assert.equal(headerLine([], "2026-11-04"), "Nothing yet");
  // E2E-013: a check that is due needs you too.
  const checked = [row({ request: 5, sentOn: "2026-01-02", status: "closed", closed: { outcome: "done", on: "2026-02-01" }, checkOn: "2026-08-01" })];
  assert.equal(headerLine(checked, "2026-11-04"), "1 check due");
  assert.equal(headerLine(checked, "2026-07-01"), "Nothing needs you");
});

test("one company is counted in the singular", () => {
  assert.equal(companiesLine(1), "1 company");
  assert.equal(companiesLine(14), "14 companies");
});
