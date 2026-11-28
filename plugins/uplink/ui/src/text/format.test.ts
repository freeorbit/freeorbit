import assert from "node:assert/strict";
import { test } from "node:test";

import type { FoundService, PrepareStatus, TakeoutSummary } from "@freeorbit/plugin-client";

import {
  appPassword,
  archiveAsideLine,
  archiveLine,
  dayLabel,
  dollars,
  gapLine,
  kindsLabel,
  missingArchiveLine,
  offerLine,
  rowLine,
  savedWhere,
  sizeLines,
  sizeNote,
  splitServer,
} from "./format.ts";

test("a day reads as a day and a month", () => {
  assert.equal(dayLabel("2026-11-02"), "2 November");
});

test("a typed server keeps its port", () => {
  assert.deepEqual(splitServer("imap.example.test:1143"), { host: "imap.example.test", port: 1143 });
  assert.equal(splitServer("imap.example.test").host, "imap.example.test");
});

// GM-26.9, GM-26.10
test("an app password loses white space of every kind", () => {
  assert.equal(appPassword(" abcd efgh\u00a0ijkl\tmnop\n"), "abcdefghijklmnop");
  assert.equal(appPassword(" \u3000\u2009 "), "", "nothing left");
});

// GM-01.8: the summary names the files it read, by their export when they share one.
test("the summary names the files it read", () => {
  const status = (fileLastPart: string | null, fileExport: string | null = null) =>
    ({ fileName: "takeout-001.zip", fileBytes: 2048, fileParts: 3, fileLastPart, fileExport }) as PrepareStatus;
  assert.match(archiveLine(status("mail-backup.zip")), /takeout-001\.zip to mail-backup\.zip, 3 files/);
  assert.equal(
    archiveLine(status("takeout-003.zip", "takeout")),
    "Read-only. takeout, 3 files, 2 KB. The files are unchanged.",
  );
  assert.equal(archiveLine({ ...status(null), fileParts: 1 }), "Read-only. takeout-001.zip, 2 KB. The file is unchanged.");
});

// GM-01.2, GM-01.3, GM-01.8 (D-GM-150, D-GM-153, D-GM-154)
test("the chosen files' lines say what each holds, what is offered, and what is left out", () => {
  assert.equal(kindsLabel(["contacts", "mail"]), "Mail, Contacts");
  assert.equal(kindsLabel(["calendars"]), "Calendar");
  assert.equal(kindsLabel([]), "No mail, contacts, or calendars");
  assert.equal(kindsLabel(null), "Known once read");
  assert.equal(offerLine([{ name: "t-2-001.zip", bytes: 2048 }]), "1 more file from this export is in this folder: t-2-001.zip, 2 KB.");
  assert.equal(
    offerLine([{ name: "a", bytes: 1 }, { name: "b", bytes: 1 }, { name: "c", bytes: 1 }]),
    "3 more files from this export are in this folder: a, b, and c.",
  );
  assert.equal(offerLine(Array(4).fill({ name: "x", bytes: 1 })), "4 more files from this export are in this folder.");
  assert.equal(gapLine(["t-002.zip"]), "t-002.zip is not in the list, so what it holds would not be read. Add it, or read without it.");
  assert.match(gapLine(["a", "b"]), /^a and b are not in the list, so what they hold/);
});

test("a row says its kinds, then which guide it has", () => {
  const row = (guide: string, kinds: string[]) => ({ kinds, guide, added: false }) as unknown as FoundService;
  assert.match(rowLine(row("yours", ["receipt"])), /Your own guide\./);
  assert.match(rowLine(row("none", ["receipt"])), /No guide yet\./);
  // GM-38.1: a found guide not checked yet says so on its row.
  assert.match(rowLine(row("found", ["receipt"])), /A guide was found, not checked yet\./);
  // GM-39.2: a flagged guide says so on its row (gm-accounts-flagged).
  assert.match(rowLine(row("flagged", ["receipt"])), /Guide flagged as wrong\./);
  // A row with no kinds ends its count with a full stop (Q-115).
  const counted = { kinds: [], guide: "none", added: false, count: 24 } as unknown as FoundService;
  assert.equal(rowLine(counted), "24 messages. No guide yet.");
});

const summary = (missing: string[]): TakeoutSummary => ({
  messages: 6,
  mailboxBytes: 2048,
  contacts: 0,
  calendars: 0,
  serviceEstimate: 3,
  missing,
});

test("a part not in the archive is said in words, never counted as zero", () => {
  const lines = sizeLines(summary(["contacts"]), false);
  assert.ok(!lines.counts.some((line) => line.includes("contact")));
  assert.deepEqual(lines.notes, ["No contacts were in this archive."]);
  assert.ok(lines.counts.includes("0 calendars"));
});

test("an archive with no mail says the mail move cannot run, with no counted zeros", () => {
  const lines = sizeLines({ ...summary(["mail"]), messages: 0, serviceEstimate: 0 }, false);
  assert.ok(!lines.counts.some((line) => /message|service|Mailbox/.test(line)));
  assert.match(lines.notes[0] ?? "", /Mail cannot be moved/);
  assert.equal(sizeNote({ ...summary(["mail"]), messages: 0 }, "ready"), "No mail in this archive. A snapshot.");
});

test("mail read over IMAP says contacts and calendars need a Takeout, with no zero", () => {
  const lines = sizeLines(summary(["contacts", "calendars"]), true);
  assert.deepEqual(lines.counts, ["6 messages", "Mailbox 2 KB", "About 3 services, an estimate"]);
  assert.equal(lines.notes.length, 1);
  assert.match(lines.notes[0] ?? "", /need a Takeout archive/);
  assert.ok(!lines.notes.some((line) => line.includes("this archive")));
});

test("a saved file names its whole folder, not just the last part", () => {
  assert.equal(
    savedWhere("/home/user/.local/share/org.freeorbit.desktop/mail.mbox"),
    "mail.mbox in /home/user/.local/share/org.freeorbit.desktop",
  );
  assert.equal(savedWhere("C:\\Users\\me\\list.csv"), "list.csv in C:\\Users\\me");
  assert.equal(savedWhere("list.csv"), "list.csv");
});

// GM-01.13
test("a missing archive is named", () => {
  assert.match(missingArchiveLine("takeout-001.zip"), /^takeout-001\.zip is no longer where you picked it\./);
  // GM-01.13: beside the steps a gone file is named, never called unchanged at 0 B.
  const base = { fileName: "takeout-001.zip", fileBytes: 0, fileParts: 1, fileLastPart: null, fileExport: null };
  const gone = { ...base, files: [{ name: "takeout-001.zip", missing: true }] } as unknown as PrepareStatus;
  const there = { ...base, fileBytes: 2048, files: [{ name: "takeout-001.zip", missing: false }] } as unknown as PrepareStatus;
  assert.match(archiveAsideLine(gone), /^takeout-001\.zip is no longer where you picked it\./);
  assert.equal(archiveAsideLine(there), "Read-only. takeout-001.zip, 2 KB. The file is unchanged.");
});

// GM-37.1: cents read as dollars on every run line and confirmation.
test("cents read as dollars", () => {
  assert.equal(dollars(93), "$0.93");
  assert.equal(dollars(1200), "$12.00");
});
