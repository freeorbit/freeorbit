import assert from "node:assert/strict";
import { test } from "node:test";

import type { RequestRow, RequestView } from "@freeorbit/plugin-client";

import { checksDue, closedLine, closedStatus, followNext, followStep, openingFollow } from "./followLines.ts";

const row = (over: object) =>
  ({ company: { id: 1, name: "Orbit Mobile" }, request: 1, rights: [], asked: [], byHand: false, sentOn: "2026-06-02", due: "2026-07-02", status: "sent", lateDays: null, letterReady: true, remindedOn: null, canRemind: false, canComplain: false, complainFrom: null, checkOn: null, complainedOn: null, closed: null, ...over }) as unknown as RequestRow;

test("the next step reads the backend's offers: a reminder first, the complaint from its day, at once after a refusal (DR-12, DR-13, MOD-069)", () => {
  const offered = { canRemind: true, canComplain: true };
  assert.equal(followNext(row({}), "2026-06-10"), null);
  assert.equal(followNext(row({ lateDays: 3, ...offered }), "2026-07-05"), "remind");
  assert.equal(followNext(row({ status: "answered-in-part", ...offered }), "2026-06-20"), "remind");
  assert.equal(followNext(row({ status: "extended", ...offered }), "2026-06-20"), null, "offered, but not a step the overview names");
  const reminded = { lateDays: 10, remindedOn: "2026-07-01", complainFrom: "2026-07-15", canComplain: true };
  assert.equal(followNext(row(reminded), "2026-07-14"), null);
  assert.equal(followNext(row(reminded), "2026-07-15"), "complain");
  // Reminded, then answered in full: the backend offers no complaint, so neither does the overview.
  assert.equal(followNext(row({ ...reminded, lateDays: null, status: "answered-in-full", canComplain: false }), "2026-07-20"), null);
  assert.equal(followNext(row({ status: "refused", canComplain: true }), "2026-06-20"), "complain");
  assert.equal(followNext(row({ status: "refused", complainedOn: "2026-06-21" }), "2026-06-22"), null);
  assert.equal(followNext(row({ lateDays: 3, closed: "given-up" }), "2026-07-05"), null);
});

const view = (over: object, follow: object = {}) =>
  ({
    sentOn: "2026-03-30",
    lateDays: null,
    follow: { closed: null, remindedOn: null, complainedOn: null, complainFrom: null, canRemind: false, canComplain: false, ...follow },
    ...over,
  }) as unknown as RequestView;

test("a sent request opens on the reminder when late, the complaint from two weeks after it, else on Wait (DR-12, DR-13, TEST-007)", () => {
  assert.equal(openingFollow(view({}), "2026-05-14"), null);
  assert.equal(openingFollow(view({ sentOn: null, lateDays: 5 }, { canRemind: true }), "2026-05-14"), null);
  assert.equal(openingFollow(view({ lateDays: 14 }, { canRemind: true, canComplain: true }), "2026-05-14"), "reminder");
  assert.equal(openingFollow(view({}, { canRemind: true, canComplain: true }), "2026-05-14"), null, "a part answer opens on Wait");
  const reminded = { remindedOn: "2026-04-27", complainFrom: "2026-05-11", canComplain: true };
  assert.equal(openingFollow(view({ lateDays: 14 }, reminded), "2026-05-10"), null);
  assert.equal(openingFollow(view({ lateDays: 14 }, reminded), "2026-05-11"), "complaint");
  assert.equal(openingFollow(view({ lateDays: 14 }, { ...reminded, complainedOn: "2026-05-12" }), "2026-05-14"), null);
  assert.equal(openingFollow(view({ lateDays: 14 }, { canRemind: true, closed: { outcome: "done", on: "2026-05-01", note: "" } }), "2026-05-14"), null);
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
  // C-DR-37
  const rows = [row({ closed: "done", checkOn: "2026-05-12" }), row({ closed: "done", checkOn: "2026-06-01" }), row({ checkOn: "2026-05-01" })];
  assert.equal(checksDue(rows, "2026-05-14").length, 1);
  assert.equal(checksDue(rows, "2026-06-01").length, 2);
});

test("the overview's Follow up line names the next step only when late or after a reminder (dr-overview)", () => {
  const list = { text: "Answered in part", state: "waiting" as const };
  assert.equal(followStep(row({ lateDays: 6, canRemind: true, canComplain: true }), "2026-07-08", list).text, "Late. Send a reminder.");
  assert.equal(followStep(row({ status: "answered-in-part" }), "2026-06-20", list).text, "Answered in part");
  assert.equal(followStep(row({ status: "answered-in-part", remindedOn: "2026-06-01", complainFrom: "2026-06-15", canComplain: true }), "2026-06-20", list).text, "Complain to the regulator.");
  assert.equal(followStep(row({ status: "answered-in-part", remindedOn: "2026-06-15" }), "2026-06-20", list).text, "Reminder sent");
});
