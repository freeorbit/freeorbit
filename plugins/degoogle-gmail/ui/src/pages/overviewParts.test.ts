import assert from "node:assert/strict";
import { test } from "node:test";

import type { Finish, FoundService, ItemStatus, ScanStatus, Tell } from "@dealphabet/plugin-client";

import { accountsPart, finishWatchNote, itemState, moveNote, scanNote, scanState } from "./overviewParts.ts";

const row = (status: string) => ({ status }) as FoundService;
const told = { nobody: true, people: [] } as unknown as Tell;
const notYet = { nobody: false, people: [] } as unknown as Tell;

test("before a scan, Accounts has not started", () => {
  const part = accountsPart([], false, notYet);
  assert.equal(part.status, "Not started");
  assert.equal(part.services, "After the scan");
});

test("handled services count, and any status but to do is handled", () => {
  const part = accountsPart([row("done"), row("skipped"), row("todo")], true, notYet);
  assert.equal(part.status, "In progress");
  assert.equal(part.services, "2 of 3");
  assert.equal(part.servicesState, "progress");
});

test("Accounts is done only when the services and the people both are", () => {
  assert.equal(accountsPart([row("done")], true, notYet).done, false);
  assert.equal(accountsPart([row("todo")], true, told).done, false);
  const part = accountsPart([row("done")], true, told);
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
  assert.equal(scanNote(scan("done", [{}, {}])), "2 found");
  assert.equal(scanState(scan("done")), "done");
});

test("a moved item's note and state agree, and name where it was imported", () => {
  const item = (state: string, importedInto: string | null = null) => ({ state, importedInto }) as unknown as ItemStatus;
  assert.equal(moveNote(item("not-started"), "Proton"), "Not started");
  assert.equal(itemState(item("saved")), "waiting");
  assert.equal(moveNote(item("imported"), "Proton"), "Done. Imported in Proton.");
  assert.equal(moveNote(item("imported", "Tuta"), "Proton"), "Done. Imported in Tuta.");
  assert.equal(itemState(item("imported")), "done");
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
