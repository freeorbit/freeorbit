import assert from "node:assert/strict";
import { test } from "node:test";

import type { Finish } from "@freeorbit/plugin-client";

import { finishSteps, type StepId } from "./finishSteps.ts";

const finish = (over: object) =>
  ({
    watch: { mode: "mailbox", pending: [], stopped: false },
    backup: "not-started",
    backupOn: null,
    retired: null,
    retiredOn: null,
    ...over,
  }) as unknown as Finish;
const step = (id: StepId, from: Finish) => finishSteps(from).find((item) => item.id === id);

test("retire waits for the backup, is ready after it, and is done once retired", () => {
  const rows: [string, Finish, string, string][] = [
    ["before the backup", finish({}), "Waits for the backup.", "none"],
    ["after a skipped backup", finish({ backup: "skipped" }), "Ready. Your choice.", "waiting"],
    ["kept dormant", finish({ backup: "done", retired: "dormant" }), "Finished.", "done"],
  ];
  for (const [what, from, note, state] of rows) {
    assert.equal(step("retire", from)?.note, note, what);
    assert.equal(step("retire", from)?.state, state, what);
  }
});

test("the backup step says done or skipped, with its day, or not done yet", () => {
  assert.deepEqual(
    ["not-started", "skipped", "done"].map((backup) => step("backup", finish({ backup }))?.state),
    ["none", "skipped", "done"],
  );
  assert.equal(step("backup", finish({}))?.note, "Not done yet.");
  assert.equal(step("backup", finish({ backup: "skipped" }))?.note, "Skipped.");
});

test("the watch note asks for a newer Takeout, or says whether watching runs", () => {
  assert.equal(step("watch", finish({ watch: { mode: "takeout", pending: [] } }))?.note, "Bring in a newer Takeout.");
  assert.equal(step("watch", finish({ watch: { mode: "mailbox", pending: [], stopped: true } }))?.note, "Stopped. Nothing new.");
});
