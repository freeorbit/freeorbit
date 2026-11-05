import assert from "node:assert/strict";
import { test } from "node:test";

import type { RequestView } from "@freeorbit/plugin-client";

import { daysLeftLine, inDaysLine, missingCount, nextStep, rowStatus, timeline } from "./progressLines.ts";

const items = ["A copy of the data", "Why they use it", "Who they shared it with", "How long they keep it", "Where it came from, if not from you", "Your rights, and how to complain"];
const view = (over: object) =>
  ({
    sentOn: "2026-10-18",
    sentBy: "form",
    status: "acknowledged",
    lateDays: null,
    deadline: { received: "2026-10-18", receivedIsGuess: false, firstDue: "2026-11-18", due: "2026-11-18", cap: "2027-01-18", claimed: null },
    events: [{ id: 1, kind: "acknowledged", on: "2026-10-21", note: "", value: "NW-55102" }],
    answerItems: items,
    ...over,
  }) as unknown as RequestView;

test("the timeline starts with the letter and reads in date order (DR-10)", () => {
  const out = timeline(
    view({
      events: [
        { id: 2, kind: "answered", on: "2026-10-27", note: "", value: "0,1,5" },
        { id: 1, kind: "acknowledged", on: "2026-10-21", note: "", value: "NW-55102" },
      ],
    }),
  );
  assert.deepEqual(out, [
    { when: "18 Oct", what: "Sent through their web form. Due 18 Nov." },
    { when: "21 Oct", what: "Acknowledged. Reference NW-55102." },
    { when: "27 Oct", what: "Answered in part: 3 of 6." },
  ]);
});

test("the next step is the due date, a pause, the missing things, or how late it is", () => {
  assert.deepEqual(nextStep(view({}), "2026-11-04"), { what: "Next: answer due 18 Nov · 14 days left", late: false });
  assert.equal(nextStep(view({ status: "waiting-on-id", deadline: null }), "2026-11-04").what, "Next: paused until you send proof");
  assert.deepEqual(nextStep(view({ lateDays: 6, deadline: { due: "2026-10-29" } }), "2026-11-04"), {
    what: "Late 6 days · no answer since 29 Oct 2026",
    late: true,
  });
  const part = view({
    status: "answered-in-part",
    events: [{ id: 1, kind: "answered", on: "2026-10-27", note: "", value: "0,1,5" }],
    lastAnswer: { on: "2026-10-27", ticks: [0, 1, 5], missing: 3, late: false },
  });
  assert.equal(missingCount(part), 3);
  assert.equal(nextStep(part, "2026-11-04").what, "Next: ask for the 3 missing things, or complain");
});

test("a row says late first, then the status, with the due date where it matters (DR-01)", () => {
  assert.deepEqual(rowStatus("sent", "2026-10-29", 6), { text: "Late 6 days", state: "waiting" });
  assert.deepEqual(rowStatus("extended", "2027-01-05", null), { text: "Extended to 5 Jan", state: "progress" });
  assert.deepEqual(rowStatus("sent", "2026-11-09", null), { text: "Due 9 Nov", state: "progress" });
  assert.equal(rowStatus("waiting-on-id", null, null).text, "Waiting on your ID");
  assert.equal(daysLeftLine("2026-11-05", "2026-11-04"), "1 day left");
  assert.equal(daysLeftLine("2026-11-04", "2026-11-04"), "due today");
  assert.equal(inDaysLine("2026-11-09", "2026-11-04"), "In 5 days");
  assert.equal(inDaysLine("2026-11-05", "2026-11-04"), "In 1 day");
  assert.equal(inDaysLine("2026-11-04", "2026-11-04"), "Due today");
});
