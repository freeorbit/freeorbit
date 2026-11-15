import assert from "node:assert/strict";
import { test } from "node:test";

import type { CopyFolder, CopyView, ItemStatus, MoveState } from "@freeorbit/plugin-client";

import { copyMatches, copyNote, copyPill, copyResult, itemNote, leadLine, moveRunning } from "./moveNotes.ts";

const folder = (fields: Partial<CopyFolder>) =>
  ({ included: true, state: "pending", copied: 0, count: 0, counted: null, accepted: false, ...fields }) as CopyFolder;
const view = (fields: Partial<CopyView>) =>
  ({ folders: [], phase: "ready", copies: 10, ...fields }) as CopyView;

test("a folder matches only when it is copied and both counts agree", () => {
  assert.equal(copyMatches(folder({ count: 5, counted: 5 })), false);
  assert.equal(copyMatches(folder({ state: "copied", count: 5 })), false);
  assert.equal(copyMatches(folder({ state: "copied", count: 5, counted: 3 })), false);
  assert.equal(copyMatches(folder({ state: "copied", count: 5, counted: 5 })), true);
});

test("a folder's result says how the counts compare", () => {
  assert.equal(copyResult(folder({}), "Fastmail"), "Not copied yet.");
  assert.equal(copyResult(folder({ state: "copied" }), "Fastmail"), "Count again to check.");
  assert.equal(copyResult(folder({ state: "copied", count: 5, counted: 5 }), "Fastmail"), "Same.");
  assert.equal(copyResult(folder({ state: "copied", count: 5, counted: 3 }), "Fastmail"), "2 fewer at Fastmail.");
  assert.equal(
    copyResult(folder({ state: "copied", count: 5, counted: 6, accepted: true }), "Fastmail"),
    "1 more at Fastmail. Accepted.",
  );
});

test("the copy note and pill follow the backend's phase", () => {
  const failed = folder({ state: "failed" });
  assert.equal(copyNote(view({ phase: "running", folders: [folder({ copied: 5 })] }), false).note, "Copying, 50%.");
  assert.equal(copyNote(view({ phase: "paused" }), false).note, "Copying paused");
  assert.equal(copyNote(view({ phase: "failed", folders: [failed] }), false).note, "1 folder failed. Retry it.");
  assert.equal(copyPill(view({ phase: "failed", folders: [failed, failed] })).label, "2 folders failed");
  assert.equal(copyNote(view({ phase: "done" }), false).state, "done");
  assert.equal(copyNote(view({ phase: "not-started" }), false).state, "none");
});

test("only a ready note names Gmail", () => {
  const ready = view({ phase: "ready", folders: [folder({})] });
  assert.equal(copyNote(ready, true).note, "Ready. 1 folders, from Gmail over IMAP.");
  assert.equal(copyNote(ready, false).note, "Ready. 1 folders.");
});

test("a saved item's note follows its state", () => {
  const item = (state: string) => ({ state, done: 1, total: 4, importedInto: null }) as unknown as ItemStatus;
  assert.equal(itemNote(item("saving"), "Fastmail", "2 MB").note, "Saving, 25%");
  assert.equal(itemNote(item("imported"), "Fastmail", "2 MB").note, "Done. Imported in Fastmail.");
  assert.equal(itemNote(item("notStarted"), "Fastmail", "2 MB").note, "Not started. 2 MB.");
  // GM-04.7: mail copied before a re-pick names where it went.
  const copied = { state: "imported", importedInto: "Fastmail", copied: true } as unknown as ItemStatus;
  assert.equal(itemNote(copied, "Proton", "2 MB").note, "Done. Copied to Fastmail.");
});

test("the page polls fast only while something runs", () => {
  const state = (mail: string, contactsItem: string, calendar: string) =>
    ({ mail: { state: mail }, contactsItem: { state: contactsItem }, calendar: { state: calendar } }) as unknown as MoveState;
  assert.equal(moveRunning(undefined), false);
  assert.equal(moveRunning(state("paused", "saved", "failed")), false);
  assert.equal(moveRunning(state("saving", "saved", "not-started")), true);
  assert.equal(moveRunning(state("imported", "not-started", "saving")), true);
});

test("the copy's lead line never says Copied for folders still to go", () => {
  const folder = (state: CopyFolder["state"]) => ({ included: true, state }) as CopyFolder;
  const three = [folder("copied"), folder("copying"), folder("pending")];
  assert.equal(leadLine("running", three, "a@b.test"), "Copying 3 folders to a@b.test.");
  assert.equal(leadLine("paused", three, "a@b.test"), "Copying 3 folders to a@b.test is paused. 1 done so far.");
  const failed = [folder("copied"), folder("failed")];
  assert.equal(leadLine("failed", failed, "a@b.test"), "Copied 1 of 2 folders to a@b.test. 1 failed.");
  assert.equal(leadLine("done", [folder("copied")], "a@b.test"), "Copied 1 folder to a@b.test.");
});
