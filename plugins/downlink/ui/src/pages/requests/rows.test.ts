import assert from "node:assert/strict";
import { test } from "node:test";

import type { RequestRow } from "@freeorbit/plugin-client";

import { companiesLine, groupRows, headerLine } from "./rows.ts";

const company = (id: number, name: string) => ({ id, name, contact: { email: "a@a.example", form: null, postal: null }, origin: "own", checked: null });
const row = (over: object) =>
  ({ company: company(1, "Streamly"), request: null, rights: [], asked: [], byHand: false, sentOn: null, due: null, letterReady: false, ...over }) as RequestRow;

test("a sent request sits in Wait with its due date, the rest in Ask (DR-06, DR-08)", () => {
  const groups = groupRows([
    row({}),
    row({ request: 2, asked: ["A copy of my data"], letterReady: true }),
    row({ request: 3, asked: ["Delete my data"], sentOn: "2026-11-04", due: "2026-12-04" }),
    row({ request: 4, asked: ["A copy of my data"], sentOn: "2026-11-04", byHand: true }),
  ]);
  assert.deepEqual(groups.map((group) => group.id), ["wait", "ask"]);
  assert.deepEqual(groups[0].rows.map((item) => item.status), ["Due 4 Dec", "Sent 4 Nov"]);
  assert.deepEqual(groups[1].rows.map((item) => [item.detail, item.status]), [
    ["Not started", "Not sent"],
    ["A copy of my data", "Letter ready"],
  ]);
  assert.equal(groups[1].rows[0].key, "company-1");
});

test("the header counts what is sent and not, and an empty list says so", () => {
  assert.equal(headerLine([row({}), row({ sentOn: "2026-11-04" })]), "1 not sent · 1 sent");
  assert.equal(headerLine([]), "Nothing yet");
});

test("one company is counted in the singular", () => {
  assert.equal(companiesLine(1), "1 company");
  assert.equal(companiesLine(14), "14 companies");
});
