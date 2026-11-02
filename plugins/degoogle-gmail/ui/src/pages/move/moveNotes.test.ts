import assert from "node:assert/strict";
import { test } from "node:test";

import type { CopyFolder, CopyView, ItemStatus } from "@dealphabet/plugin-client";

import { copyNote, copyResult, fromGmail, itemNote } from "./moveNotes.ts";

const folder = (fields: Partial<CopyFolder>) =>
  ({ included: true, state: "pending", copied: 0, count: 0, counted: null, accepted: false, ...fields }) as CopyFolder;
const view = (fields: Partial<CopyView>) =>
  ({ folders: [], running: false, paused: false, connected: true, copies: 10, ...fields }) as CopyView;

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

test("the copy note follows the job, then the folders", () => {
  const failed = folder({ state: "failed" });
  assert.equal(copyNote(view({ running: true, folders: [folder({ copied: 5 })] })).note, "Copying, 50%.");
  assert.equal(copyNote(view({ paused: true })).note, "Copying paused");
  assert.equal(copyNote(view({ folders: [failed] })).note, "1 folder failed. Retry it.");
  assert.equal(copyNote(view({ folders: [folder({ state: "copied", copied: 10 })] })).state, "done");
  assert.equal(copyNote(view({ folders: [folder({})] })).note, "Ready. 1 folders.");
  assert.equal(copyNote(view({ connected: false })).state, "none");
});

test("only a ready note names Gmail", () => {
  assert.equal(fromGmail({ note: "Ready. 3 folders." }, true).note, "Ready. 3 folders, from Gmail over IMAP.");
  assert.equal(fromGmail({ note: "Ready. 3 folders." }, false).note, "Ready. 3 folders.");
  assert.equal(fromGmail({ note: "Saving" }, true).note, "Saving");
});

test("a saved item's note follows its state", () => {
  const item = (state: string) => ({ state, done: 1, total: 4, importedInto: null }) as unknown as ItemStatus;
  assert.equal(itemNote(item("saving"), "Fastmail", "2 MB").note, "Saving, 25%");
  assert.equal(itemNote(item("imported"), "Fastmail", "2 MB").note, "Done. Imported in Fastmail.");
  assert.equal(itemNote(item("notStarted"), "Fastmail", "2 MB").note, "Not started. 2 MB.");
});
