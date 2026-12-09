import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import type { Event, RequestView, Status } from "@freeorbit/plugin-client";

import { shortDate } from "../../../text/dates.ts";

import { STATUS_LABEL, daysLeftLine, eventLine, inDaysLine, missingCount, nextStep, rowStatus, timeline } from "./progressLines.ts";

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
    answers: [{ event: 2, came: 3, of: 6, full: false }],
    follow: { closed: null, checkOn: null, remindedOn: null, complainedOn: null, complainFrom: null },
    ...over,
  }) as unknown as RequestView;

test("the timeline starts with the letter and reads in date order (DR-10)", () => {
  // DR-10.2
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

test("once they ask for proof, the first due date reads as passed, paused while waiting (E2E-012)", () => {
  const asked = [{ id: 1, kind: "id-asked", on: "2026-10-21", note: "", value: null }];
  assert.equal(timeline(view({ status: "waiting-on-id", events: asked }))[0]?.what, "Sent through their web form. Was due 18 Nov, paused.");
  assert.equal(timeline(view({ status: "sent", events: asked }))[0]?.what, "Sent through their web form. Was due 18 Nov.");
});

test("an answer to a request kept by hand reads in full, as the backend counts it (UI-009)", () => {
  const byHand = view({
    deadline: null,
    answerItems: [],
    events: [{ id: 3, kind: "answered", on: "2026-10-27", note: "", value: "" }],
    answers: [{ event: 3, came: 0, of: 0, full: true }],
  });
  assert.equal(timeline(byHand)[1]?.what, "Answered in full.");
});

test("the next step is the due date, a pause, the missing things, or how late it is", () => {
  // DR-11.1
  assert.deepEqual(nextStep(view({}), "2026-11-04"), { what: "Next: answer due 18 Nov · 14 days left", late: false });
  assert.equal(nextStep(view({ status: "waiting-on-id", deadline: null }), "2026-11-04").what, "Next: paused until you send proof");
  assert.deepEqual(nextStep(view({ lateDays: 6, deadline: { due: "2026-10-29" } }), "2026-11-04"), {
    what: "Late 6 days · no answer since 29 Oct 2026",
    late: true,
  });
  // D-DR-064: a late part answer still says what is missing; its row says how late.
  assert.deepEqual(
    nextStep(
      view({
        status: "answered-in-part",
        lateDays: 6,
        deadline: { due: "2026-10-29" },
        lastAnswer: { on: "2026-10-27", ticks: [0, 1], missing: 4, late: false },
      }),
      "2026-11-04",
    ),
    { what: "Next: ask for the 4 missing things, or complain", late: true },
  );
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

test("after a reminder, a complaint, or closing, the next step says what comes (DR-12 to DR-15)", () => {
  const follow = (over: object) => ({ closed: null, checkOn: null, remindedOn: null, complainedOn: null, complainFrom: null, ...over });
  const late = { lateDays: 20, status: "sent" };
  assert.equal(
    nextStep(view({ ...late, follow: follow({ remindedOn: "2026-11-01", complainFrom: "2026-11-15" }) }), "2026-11-07").what,
    "Next: if nothing comes by 15 Nov 2026, complain",
  );
  assert.equal(
    nextStep(view({ ...late, follow: follow({ remindedOn: "2026-11-01", complainFrom: "2026-11-15" }) }), "2026-11-15").what,
    "Next: the wait after the reminder is over, so complain",
  );
  assert.equal(nextStep(view({ follow: follow({ complainedOn: "2026-11-20" }) }), "2026-11-21").what, "Next: wait for the regulator, which may take months");
  assert.equal(
    nextStep(view({ follow: follow({ closed: { outcome: "done", on: "2026-06-30", note: "" }, checkOn: "2027-01-12" }) }), "2026-07-01").what,
    "Next: check again on 12 Jan 2027",
  );
});

// D-DR-066, MOD-185: the timeline words each status and event as the CSV
// export does; export.rs checks the export against the same file.
test("the timeline words history as the export does", () => {
  const golden = readFileSync(new URL("../../../../../backend/tests/history-lines.txt", import.meta.url), "utf8");
  const rows = golden
    .split("\n")
    .filter((line) => line.trim() && !line.startsWith("#"))
    .map((line) => line.split("|").map((cell) => cell.trim()));
  assert.ok(rows.length > 0);
  for (const [what, kind, value, words] of rows) {
    if (what === "status") {
      assert.equal(STATUS_LABEL[kind as Status], words, kind);
      continue;
    }
    const answered = kind === "answered";
    const undone = kind === "undone";
    const part = answered ? value.split("/").map(Number) : [];
    const event = {
      id: 1,
      kind,
      on: "2026-03-01",
      note: "",
      value: answered || undone || !value ? null : value,
      letter: undone && value ? value : null,
    } as unknown as Event;
    const answers = part.length === 2 ? [{ event: 1, came: part[0], of: part[1], full: false }] : [];
    assert.equal(eventLine(event, answers), words.replace("{date}", value && shortDate(value)), `${kind} ${value}`);
  }
});
