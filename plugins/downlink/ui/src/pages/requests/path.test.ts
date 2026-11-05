import assert from "node:assert/strict";
import { test } from "node:test";

import type { RequestView } from "@freeorbit/plugin-client";

import { closedWait, stageStatus } from "./path.ts";

const view = (over: object, follow: object = {}) =>
  ({
    sentOn: "2026-03-30",
    status: "sent",
    lateDays: null,
    deadline: { due: "2026-04-30" },
    events: [],
    follow: { closed: null, remindedOn: null, complainedOn: null, complainFrom: null, canRemind: false, canComplain: false, ...follow },
    ...over,
  }) as unknown as RequestView;

const closed = { outcome: "done", on: "2026-06-01", note: "" };

test("the path before sending says where the letter is (TEST-007)", () => {
  assert.deepEqual(stageStatus("ask", null, "ask", null), { text: "In progress", state: "progress" });
  assert.deepEqual(stageStatus("ask", null, "send", null), { text: "Done", state: "done" });
  assert.deepEqual(stageStatus("send", null, "letter", null), { text: "Not yet", state: "none" });
  assert.deepEqual(stageStatus("send", view({ sentOn: null }), "send", null), { text: "In progress", state: "progress" });
  assert.deepEqual(stageStatus("wait", view({ sentOn: null }), "send", null), { text: "Not yet", state: "none" });
  assert.deepEqual(stageStatus("send", view({}), "ask", null), { text: "Sent 30 Mar", state: "done" });
});

test("the Wait stage says the status, a pause for ID, or how a closed request last went (TEST-007)", () => {
  assert.deepEqual(stageStatus("wait", view({}), "ask", null), { text: "Due 30 Apr", state: "progress" });
  assert.deepEqual(stageStatus("wait", view({ status: "waiting-on-id" }), "ask", null), { text: "Paused for ID", state: "waiting" });
  assert.deepEqual(stageStatus("wait", view({ lateDays: 6 }), "ask", null), { text: "Late 6 days", state: "waiting" });
  // Date order, not the order entered: the refusal came after the answer.
  const events = [
    { id: 2, kind: "refused", on: "2026-05-20", note: "", value: null },
    { id: 3, kind: "answered", on: "2026-05-02", note: "", value: "0" },
  ];
  assert.deepEqual(closedWait(view({ events })), { text: "Refused", state: "failed" });
  assert.deepEqual(stageStatus("wait", view({ events: [] }, { closed }), "ask", null), { text: "No answer", state: "none" });
});

test("the Follow up stage says the letter open, what was sent, or what is offered (DR-12 to DR-14, TEST-007)", () => {
  assert.deepEqual(stageStatus("follow", view({}, { closed }), "ask", null), { text: "Closed 1 Jun", state: "done" });
  assert.deepEqual(stageStatus("follow", view({}, { closed: { ...closed, outcome: "given-up" } }), "ask", null).state, "skipped");
  assert.deepEqual(stageStatus("follow", view({}, { canRemind: true }), "ask", "complaint"), { text: "Complaint", state: "progress" });
  assert.deepEqual(stageStatus("follow", view({}, { complainedOn: "2026-05-20" }), "ask", null), { text: "Complaint sent", state: "progress" });
  assert.deepEqual(stageStatus("follow", view({}, { remindedOn: "2026-05-01" }), "ask", null), { text: "Reminder sent", state: "progress" });
  assert.deepEqual(stageStatus("follow", view({}, { canRemind: true, canComplain: true }), "ask", null), { text: "Reminder offered", state: "none" });
  assert.deepEqual(stageStatus("follow", view({}, { canComplain: true }), "ask", null), { text: "Complaint offered", state: "none" });
  assert.deepEqual(stageStatus("follow", view({}), "ask", null), { text: "If needed", state: "none" });
});
