import assert from "node:assert/strict";
import { test } from "node:test";

import type { Finish, FoundService, ItemStatus, MoveView, PrepareStatus, ScanStatus, TellSummary } from "@freeorbit/plugin-client";

import {
  accountsNote,
  accountsProgress,
  finishBeforeMove,
  overallLine,
  overviewLead,
  prepareSummary,
  accountsPart,
  bringStep,
  checkStep,
  finishWatchNote,
  itemStep,
  mailStep,
  movePart,
  scanNote,
  scanState,
  sizeStep,
} from "./overviewParts.ts";

const row = (status: string) => ({ status }) as FoundService;
const summary = (nobody: boolean, picked: number): TellSummary => ({ nobody, picked, pending: picked, byHand: false, oldAddress: null });
const told = summary(true, 0);
const notYet = summary(false, 0);

test("before a scan, Accounts has not started", () => {
  const part = accountsPart([], "idle", notYet);
  assert.equal(part.status, "Not started");
  assert.equal(part.services, "After the scan");
});

test("a scan that has begun puts Accounts in progress, with no service handled yet", () => {
  assert.equal(accountsPart([], "running", notYet).status, "In progress");
  assert.equal(accountsPart([], "need-archive", notYet).state, "none");
  assert.equal(accountsPart([], undefined, null).status, "Not started");
});

test("a person picked starts the Tell line, and the words come from the Tell status", () => {
  const picked = summary(false, 1);
  const part = accountsPart([], "idle", picked);
  assert.equal(part.status, "In progress");
  assert.equal(part.tell, "1 picked");
  assert.equal(part.tellState, "progress");
  assert.equal(accountsPart([], "idle", null).tell, "Not started");
});

test("handled services count, and any status but to do is handled", () => {
  const part = accountsPart([row("done"), row("skipped"), row("todo")], "done", notYet);
  assert.equal(part.status, "In progress");
  assert.equal(part.services, "2 of 3");
  assert.equal(part.servicesState, "progress");
});

test("Accounts is done only when the services and the people both are", () => {
  assert.equal(accountsPart([row("done")], "done", notYet).done, false);
  assert.equal(accountsPart([row("todo")], "done", told).done, false);
  const part = accountsPart([row("done")], "done", told);
  assert.equal(part.done, true);
  assert.equal(part.status, "Done");
});

test("the scan says where it stands, and how many it found when done", () => {
  const scan = (phase: string, services: unknown[] = []) => ({ phase, services, done: 1, total: 4 }) as unknown as ScanStatus;
  assert.equal(scanNote(null), "Not started");
  assert.equal(scanState(scan("need-archive")), "none");
  assert.equal(scanNote(scan("running")), "25%");
  assert.equal(scanState(scan("paused")), "waiting");
  assert.equal(scanNote(scan("failed")), "Stopped");
  assert.equal(scanNote(scan("done")), "None found");
  assert.equal(scanNote(scan("done", [{}, {}])), "Done, 2 found");
  assert.equal(scanState(scan("done")), "done");
});

test("the watch step puts proposals first, then a newer Takeout, then whether it runs", () => {
  const finish = (pending: number, mode: string, stopped = false) =>
    ({ watch: { pending: Array(pending).fill({}), mode, stopped } }) as unknown as Finish;
  assert.equal(finishWatchNote(null), "Not started");
  assert.equal(finishWatchNote(finish(2, "takeout")), "2 to review");
  assert.equal(finishWatchNote(finish(0, "takeout")), "Needs a newer Takeout");
  assert.equal(finishWatchNote(finish(0, "imap", true)), "Stopped");
  assert.equal(finishWatchNote(finish(0, "imap")), "Watching");
});

test("the Accounts note follows the scan and names the mail source", () => {
  const scan = (phase: string, services: unknown[] = []) => ({ phase, services }) as unknown as ScanStatus;
  assert.deepEqual(accountsNote(null, false), { text: "Needs a Takeout archive.", needsMail: true });
  assert.deepEqual(accountsNote(scan("need-archive"), true), { text: "Needs your mail.", needsMail: true });
  assert.equal(accountsNote(scan("idle"), false).text, "Scan the archive for services.");
  assert.equal(accountsNote(scan("idle"), true).text, "Scan your mail for services.");
  assert.equal(accountsNote(scan("running"), true).text, "The scan reads headers only.");
  const rows = [
    { status: "done", name: "Wise", category: "Finance" },
    { status: "todo", name: "Chase", category: "Finance" },
  ];
  assert.equal(accountsNote(scan("done", rows), false).text, "Next on the list: Chase, Finance.");
  assert.equal(accountsNote(scan("done", rows.slice(0, 1)), false).text, "Every service is handled.");
});

test("the read step and the size step read the phase, not their own words", () => {
  assert.deepEqual(bringStep(undefined), { status: "Not started", state: "none" });
  assert.deepEqual(bringStep("none"), { status: "Not started", state: "none" });
  assert.deepEqual(bringStep("running"), { status: "Reading…", state: "progress" });
  assert.equal(bringStep("failed").state, "failed");
  assert.equal(bringStep("ready").state, "done");
  const prepare = (over: object) => ({ phase: "none", summary: null, mailFromGmail: false, ...over }) as unknown as PrepareStatus;
  assert.equal(sizeStep(null).status, "Not started");
  assert.equal(sizeStep(prepare({ phase: "noted" })).status, "Not started");
  assert.equal(sizeStep(prepare({ phase: "running" })).status, "Reading…");
  const summary = { messages: 2, serviceEstimate: 1, missing: [] };
  assert.match(sizeStep(prepare({ phase: "ready", summary, mailFromGmail: true })).status, /live/);
});

const moveState = (over: object = {}) =>
  ({
    mailFromGmail: false,
    archive: true,
    mail: { state: "not-started" },
    contactsItem: { state: "not-started" },
    calendar: { state: "not-started" },
    messagesInFile: 10,
    contacts: 1,
    calendars: [],
    check: [],
    checkDone: false,
    forward: { turnedOn: false, added: false },
    review: { filters: [], labels: [], filterFile: false },
    ...over,
  }) as unknown as MoveView["state"];
const copyView = (over: object) => ({ phase: "ready", folders: [], copies: 0, checked: false, ...over });

test("the Move block says done, waiting, or in progress from the state", () => {
  assert.equal(movePart(null, "Proton").status, "Not started");
  assert.equal(movePart(moveState(), "Proton").status, "Not started");
  assert.equal(movePart(moveState({ checkDone: true }), "Proton").status, "Done");
  assert.equal(movePart(moveState({ mail: { state: "saved" } }), "Proton").status, "Waiting on you");
  assert.equal(movePart(moveState({ mail: { state: "saving", done: 1, total: 2 } }), "Proton").status, "In progress");
  assert.equal(movePart(moveState({ forward: { turnedOn: true, keepCopy: true } }), "Proton").status, "In progress");
  const failed = { copy: copyView({ phase: "failed" }) };
  assert.equal(movePart(moveState(failed), "Fastmail").status, "Waiting on you");
  assert.equal(movePart(moveState({ copy: copyView({ phase: "running" }) }), "Fastmail").status, "In progress");
});

test("the Move block's mail line speaks of the copy when there is one", () => {
  const running = moveState({ copy: copyView({ phase: "running" }), mail: { state: "saving" } });
  assert.deepEqual(mailStep(running, "Fastmail"), { status: "Copying, 0%.", state: "progress" });
  assert.equal(mailStep(moveState({ mail: { state: "saved" } }), "Proton").status, "File saved. Waiting on you.");
});

test("a moved item's line is the Move page's step, and names where it was imported", () => {
  const item = (state: string, importedInto: string | null = null) => ({ state, importedInto }) as unknown as ItemStatus;
  assert.deepEqual(itemStep(moveState(), "Proton", "contacts"), { status: "Not started", state: "none" });
  assert.equal(itemStep(moveState({ contactsItem: item("saved") }), "Proton", "contacts").state, "waiting");
  const imported = (into: string | null) => itemStep(moveState({ calendar: item("imported", into) }), "Proton", "calendar");
  assert.deepEqual(imported(null), { status: "Done. Imported in Proton.", state: "done" });
  assert.equal(imported("Tuta").status, "Done. Imported in Tuta.");
});

test("with mail over IMAP and no archive, a moved item needs a Takeout archive, as on Move", () => {
  const imap = moveState({ mailFromGmail: true, archive: false });
  assert.deepEqual(itemStep(imap, "Proton", "contacts"), { status: "Needs a Takeout archive.", state: "none" });
  assert.equal(itemStep(imap, "Proton", "calendar").status, "Needs a Takeout archive.");
  const skipped = moveState({ mailFromGmail: true, archive: false, calendar: { state: "skipped" } });
  assert.equal(itemStep(skipped, "Proton", "calendar").status, "Skipped");
});

test("the check line names the copy for an IMAP provider, and reads what is open", () => {
  assert.deepEqual(checkStep(moveState()), { status: "After an import", state: "none" });
  assert.deepEqual(checkStep(moveState({ copy: copyView({}) })), { status: "After the copy", state: "none" });
  const retry = copyView({ folders: [{ name: "Travel", included: true, state: "failed" }] });
  assert.deepEqual(checkStep(moveState({ copy: retry })), { status: "After the retry", state: "none" });
  assert.deepEqual(checkStep(moveState({ checkDone: true })), { status: "Done", state: "done" });
  const differs = { item: "contacts", result: "differs", accepted: false };
  assert.deepEqual(checkStep(moveState({ check: [differs] })), { status: "Contacts differs. Waiting on you.", state: "waiting" });
});

test("the overview's lines follow the frames: lead, overall, Prepare done, Accounts progress, and Finish before the move", () => {
  assert.equal(
    overviewLead("mara.lindqvist@gmail.test", "you@proton.example.net"),
    "Moving mara.lindqvist@gmail.test to you@proton.example.net. Do the parts in any order. A part that needs another one first says so.",
  );
  assert.match(overviewLead(null, null), /^Move your email, for Gmail™\./);
  assert.equal(overallLine(0, false, null), "Not started. 0 of 4 parts done.");
  assert.equal(overallLine(1, true, { name: "Move", state: "waiting", imports: true }), "1 of 4 parts done. Move is waiting on your import.");
  assert.equal(overallLine(1, true, { name: "Move", state: "waiting", imports: false }), "1 of 4 parts done. Move is waiting on you.");
  assert.equal(overallLine(1, true, { name: "Move", state: "progress", imports: false }), "1 of 4 parts done. Move is under way.");
  assert.equal(overallLine(4, true, null), "Done. 4 of 4 parts done.");
  assert.equal(
    prepareSummary("Proton Mail", "you@proton.example.net", false),
    "Your Takeout was read, read-only. You picked Proton Mail and set up you@proton.example.net.",
  );
  const rows = [{ status: "done" }, { status: "todo" }, { status: "skipped" }, { status: "todo" }] as unknown as FoundService[];
  assert.deepEqual(accountsProgress(rows), { line: "2 of 4 services handled. 2 to do.", share: 0.5 });
  assert.equal(accountsProgress([]), null);
  assert.deepEqual(finishBeforeMove(false, false), { watch: "Not started", retire: "Not started" });
  assert.deepEqual(finishBeforeMove(true, false), { watch: "Needs forwarding on", retire: "Needs Move done" });
  assert.equal(finishBeforeMove(true, true), null);
});
