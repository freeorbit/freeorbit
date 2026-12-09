import assert from "node:assert/strict";
import { test } from "node:test";

import type { RequestView } from "@freeorbit/plugin-client";

import {
  canComplain,
  capLine,
  daysBetween,
  deadlineHelp,
  dueCount,
  dueRuleLine,
  extensionLimitLine,
  gotLine,
  marksFor,
  monthWords,
  moreMonthWords,
  idHelp,
  proofLines,
  wayWords,
} from "./dueLines.ts";

const gdpr = { months: 1, extensionMonths: 2, extensionWords: "Up to two more months.", idRule: "pause", reminderWords: "" } as const;
const uk = { ...gdpr, idRule: "restart" } as const;
const view = (over: object) =>
  ({
    sentOn: "2026-10-18",
    sentBy: "form",
    status: "acknowledged",
    lateDays: null,
    owesAnswer: true,
    lastAnswer: null,
    periods: gdpr,
    deadline: { received: "2026-10-18", receivedIsGuess: false, firstDue: "2026-11-18", due: "2026-11-18", cap: "2027-01-18", claimed: null },
    events: [],
    ...over,
  }) as unknown as RequestView;

test("periods are said from the law's own numbers (MOD-063)", () => {
  assert.equal(monthWords(1), "one month");
  assert.equal(monthWords(3), "three months");
  assert.equal(moreMonthWords(2), "two more months");
  assert.equal(moreMonthWords(1), "one more month");
  assert.equal(dueRuleLine(gdpr), "One month from the day they got it, or the next working day.");
  assert.equal(dueRuleLine({ ...gdpr, months: 3 }), "Three months from the day they got it, or the next working day.");
  assert.equal(dueRuleLine(null), "A request kept by hand has no due date.");
  assert.match(deadlineHelp("Northwind", gdpr), /within one month of getting your request\. It can take up to two more months .* within the first month\./);
  assert.match(deadlineHelp("Northwind", { ...gdpr, months: 3 }), /within three months .* within the first three months\./);
  assert.match(deadlineHelp("Northwind", gdpr), /off a weekend, not a public holiday/);
});

test("proof resumes the days left under the GDPR and starts a new month in the UK (DR-11.3, D-DR-074)", () => {
  assert.equal(proofLines(gdpr).paused, "The deadline is paused. When they get your proof, the days left start again.");
  assert.equal(proofLines(uk).paused, "The deadline is paused. When they get your proof, a new month starts.");
  assert.equal(proofLines(uk).then, "Then it is due one month from the day they get it.");
  const help = idHelp(view({ law: "UK GDPR", periods: uk }));
  assert.match(help, /under the UK GDPR a new month then starts\. If they asked for proof late, the clock may not have stopped at all\./);
  assert.match(idHelp(view({ law: "GDPR", periods: gdpr })), /then the days left start again\./);
});

test("the due box says how it went and when they got it", () => {
  assert.equal(wayWords("form"), "through their web form");
  assert.equal(gotLine(view({})), "Sent 18 Oct through their web form, so they got it that day.");
  const post = view({ sentBy: "post", deadline: { received: "2026-10-21", receivedIsGuess: true, due: "2026-11-21" } });
  assert.equal(gotLine(post), "Sent 18 Oct by post. It should have arrived by 21 Oct, a guess.");
  assert.equal(daysBetween("2026-11-04", "2026-11-18"), 14);
});

test("days left or late show only while the company owes an answer", () => {
  assert.deepEqual(dueCount(view({}), "2026-11-04"), { label: "Left", value: "14 days" });
  assert.deepEqual(dueCount(view({}), "2026-11-18"), { label: "Left", value: "due today" });
  assert.deepEqual(dueCount(view({ lateDays: 6 }), "2026-11-24"), { label: "Late", value: "6 days" });
  assert.equal(dueCount(view({ owesAnswer: false }), "2026-11-04"), null);
});

test("each status offers the marks its frame shows (DR-10)", () => {
  assert.deepEqual(marksFor("extended"), ["answered", "refused", "id-asked"]);
  assert.deepEqual(marksFor("refused"), ["answered"]);
  assert.deepEqual(marksFor("sent"), ["acknowledged", "id-asked", "extended", "answered", "refused"]);
});

test("an extension past the law stops at the cap, and says so", () => {
  const capped = view({ status: "extended", deadline: { due: "2027-01-05", cap: "2027-01-05", claimed: "2027-02-15" } });
  assert.equal(
    capLine(capped),
    "They said 15 Feb 2027. The law allows two more months at most, so the due date is 5 Jan 2027. Their date is kept in the progress.",
  );
  assert.equal(capLine(view({ status: "extended", deadline: { due: "2027-01-05", claimed: "2026-12-20" } })), undefined);
  assert.match(extensionLimitLine(view({})) ?? "", /two more months at most: until 18 Jan 2027/);
});

test("an answer can be complained about once it came late or is late now", () => {
  assert.equal(canComplain(view({ lastAnswer: { on: "2026-10-27", ticks: [0], missing: 5, late: false } })), false);
  assert.equal(canComplain(view({ lastAnswer: { on: "2026-11-20", ticks: [0], missing: 5, late: true } })), true);
  assert.equal(canComplain(view({ lateDays: 3 })), true);
});
