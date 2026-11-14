import assert from "node:assert/strict";
import { test } from "node:test";

import type { CheckRow, CopyView, MoveView } from "@freeorbit/plugin-client";

import { checkPill, moveSteps, needsArchive } from "./moveSteps.ts";

type State = MoveView["state"];
const item = (state: string) => ({ state, done: 0, total: 0 });
const state = (over: object = {}) =>
  ({
    mailFromGmail: false,
    archive: "takeout.zip",
    mail: item("not-started"),
    contactsItem: item("not-started"),
    calendar: item("not-started"),
    messagesInFile: 1200,
    contacts: 1,
    calendars: [],
    check: [],
    checkDone: false,
    forward: { turnedOn: false, added: false },
    review: { filters: [], labels: [], filterFile: false },
    ...over,
  }) as unknown as State;
const note = (from: State, id: string) => moveSteps(from, "Proton").find((step) => step.id === id)?.note;

test("the steps run in the order of the move", () => {
  assert.deepEqual(moveSteps(state(), "Proton").map((step) => step.id), [
    "mail",
    "contacts",
    "calendar",
    "check",
    "forward",
    "filters",
  ]);
});

test("a saved file needs an archive only for mail from Gmail over IMAP, and skipped stays skipped", () => {
  // GM-26.5
  const imap = state({ mailFromGmail: true, archive: null });
  assert.equal(needsArchive(imap, imap.mail), true);
  assert.equal(needsArchive(imap, item("skipped") as State["mail"]), false);
  assert.equal(needsArchive(state(), item("not-started") as State["mail"]), false);
  assert.equal(note(imap, "contacts"), "Needs a Takeout archive.");
});

test("the mail step counts messages, and the copy takes over when there is one", () => {
  assert.equal(note(state(), "mail"), "Not started. 1,200 messages.");
  assert.equal(note(state({ copy: { phase: "paused", folders: [], copies: 0 } }), "mail"), "Copying paused");
});

test("the check step puts done first, then a folder, then a row, then waiting", () => {
  const folder = { name: "Inbox", included: true, state: "copied", counted: 9, count: 10, accepted: false };
  const differs = { item: "contacts", result: "differs", accepted: false };
  const waiting = { item: "calendar", result: "waiting", accepted: false };
  const copy = { phase: "done", folders: [folder], copies: 10 };
  assert.equal(note(state({ checkDone: true, copy }), "check"), "Done");
  assert.equal(note(state({ copy, check: [differs] }), "check"), "Inbox differs. Waiting on you.");
  assert.equal(note(state({ check: [differs] }), "check"), "Contacts differs. Waiting on you.");
  assert.equal(note(state({ check: [waiting] }), "check"), "Waiting on you");
  assert.equal(note(state(), "check"), "Ready after an import.");
});

test("with a copy, mail rows do not count toward the check", () => {
  const copy = { phase: "done", folders: [], copies: 0 };
  const row = { item: "mail", result: "differs", accepted: false };
  assert.equal(note(state({ copy, check: [row] }), "check"), "Ready after the copy.");
  assert.equal(note(state({ check: [row] }), "check"), "Mail differs. Waiting on you.");
});

test("the check waits for the copy until the folders are settled, then for an import", () => {
  const copy = (checked: boolean) => ({ phase: "running", folders: [], copies: 0, checked });
  assert.equal(note(state({ copy: copy(false) }), "check"), "Ready after the copy.");
  assert.equal(note(state({ copy: copy(true) }), "check"), "Ready after an import.");
});

test("the check pill reads the rows and the copy", () => {
  const row = (over: object) => ({ item: "contacts", skipped: false, saved: null, result: "not-counted", accepted: false, ...over }) as unknown as CheckRow;
  const imported = { saved: 4, providerName: "Proton" };
  const pill = (rows: CheckRow[], copy: object | null = null) => checkPill(rows, copy as CopyView | null).label;
  assert.equal(pill([row({})]), "Not started");
  assert.equal(pill([row({ saved: 4, result: "waiting" })]), "Waiting on you");
  assert.equal(pill([row({ ...imported, result: "differs" })]), "Waiting on you");
  assert.equal(pill([row({ ...imported, result: "differs", accepted: true }), row({ skipped: true })]), "Done");
  // A file saved but not imported is not settled, even when the counts agree.
  assert.equal(pill([row({ saved: 4, result: "same" })]), "In progress");
  assert.equal(pill([row({ ...imported, result: "same" })], { folders: [], checked: false }), "In progress");
  assert.equal(pill([row({ skipped: true })], { folders: [], checked: true }), "Done");
  const folder = { included: true, state: "copied", counted: null, count: 3, accepted: false };
  assert.equal(pill([row({})], { folders: [folder], checked: false }), "In progress");
  assert.equal(pill([row({})], { folders: [{ ...folder, counted: 2 }], checked: false }), "Waiting on you");
  assert.equal(pill([row({})], { folders: [], checked: false }), "Not started");
});
