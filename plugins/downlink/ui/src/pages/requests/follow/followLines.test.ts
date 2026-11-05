import assert from "node:assert/strict";
import { test } from "node:test";

import type { RequestRow } from "@freeorbit/plugin-client";

import { checksDue, closedLine, closedStatus, followNext, followStep } from "./followLines.ts";

const row = (over: object) =>
  ({ company: { id: 1, name: "Orbit Mobile" }, request: 1, rights: [], asked: [], byHand: false, sentOn: "2026-06-02", due: "2026-07-02", status: "sent", lateDays: null, letterReady: true, remindedOn: null, checkOn: null, complainedOn: null, closed: null, ...over }) as unknown as RequestRow;

test("a reminder comes first, the complaint 14 days after it, and at once after a refusal (DR-12, DR-13)", () => {
  assert.equal(followNext(row({}), "2026-06-10"), null);
  assert.equal(followNext(row({ lateDays: 3 }), "2026-07-05"), "remind");
  assert.equal(followNext(row({ status: "answered-in-part" }), "2026-06-20"), "remind");
  assert.equal(followNext(row({ lateDays: 10, remindedOn: "2026-07-01" }), "2026-07-14"), null);
  assert.equal(followNext(row({ lateDays: 11, remindedOn: "2026-07-01" }), "2026-07-15"), "complain");
  assert.equal(followNext(row({ status: "refused" }), "2026-06-20"), "complain");
  assert.equal(followNext(row({ status: "refused", complainedOn: "2026-06-21" }), "2026-06-22"), null);
  assert.equal(followNext(row({ lateDays: 3, closed: "given-up" }), "2026-07-05"), null);
});

test("a closed row says how it ended and its check, and the overview counts them (dr-requests-closed, dr-overview)", () => {
  assert.deepEqual(closedStatus(row({ closed: "done", checkOn: "2027-01-12" })), { text: "Done · check 12 Jan", state: "done" });
  assert.deepEqual(closedStatus(row({ closed: "given-up" })), { text: "Given up", state: "skipped" });
  const rows = [row({ closed: "done", checkOn: "2027-01-12" }), row({ closed: "done" }), row({ closed: "given-up" }), row({ closed: "done" }), row({})];
  assert.deepEqual(closedLine(rows), { text: "4, one check due 12 Jan", state: "done" });
  assert.deepEqual(closedLine([row({})]), { text: "None", state: "none" });
  assert.equal(closedLine([...rows, row({ closed: "done", checkOn: "2026-12-01" })]).text, "5, 2 checks, the next 1 Dec");
});

test("a check is due from its day, not before (DR-15)", () => {
  const rows = [row({ closed: "done", checkOn: "2026-05-12" }), row({ closed: "done", checkOn: "2026-06-01" }), row({ checkOn: "2026-05-01" })];
  assert.equal(checksDue(rows, "2026-05-14").length, 1);
  assert.equal(checksDue(rows, "2026-06-01").length, 2);
});

test("the overview's Follow up line names the next step only when late or after a reminder (dr-overview)", () => {
  const list = { text: "Answered in part", state: "waiting" as const };
  assert.equal(followStep(row({ lateDays: 6 }), "2026-07-08", list).text, "Late. Send a reminder.");
  assert.equal(followStep(row({ status: "answered-in-part" }), "2026-06-20", list).text, "Answered in part");
  assert.equal(followStep(row({ status: "answered-in-part", remindedOn: "2026-06-01" }), "2026-06-20", list).text, "Complain to the regulator.");
  assert.equal(followStep(row({ status: "answered-in-part", remindedOn: "2026-06-15" }), "2026-06-20", list).text, "Reminder sent");
});
