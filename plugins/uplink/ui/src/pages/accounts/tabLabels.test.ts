import assert from "node:assert/strict";
import { test } from "node:test";

import type { GuidesView } from "@freeorbit/plugin-client";

import { guidesNote, scanNote, tellNote } from "./tabLabels.ts";

test("tabs show a status with its icon, or a plain count, as the frames draw them", () => {
  assert.deepEqual(scanNote("running", 48, 100), { text: "48%" });
  assert.deepEqual(scanNote("done", 10, 10), { text: "Done", state: "done" });
  assert.equal(scanNote("need-archive", 0, 0), null);
  assert.deepEqual(tellNote("Not started"), { text: "Not started", state: "none" });
  assert.deepEqual(tellNote("12 picked"), { text: "12 picked" });
  assert.equal(tellNote(""), null);
});

// GM-35.1, UI-061, MOD-431: the Guides tab says how many key services to find,
// the backend's one count, or how far a run has come, as the run panel counts it.
test("the Guides tab counts key services to find, or a run's progress", () => {
  const view = (run: unknown) => ({ lists: { keyToFind: 5 }, run }) as unknown as GuidesView;
  assert.deepEqual(guidesNote(view(null)), { text: "5 to find" });
  const services = [{ state: "done" }, { state: "searching" }, { state: "waiting" }, { state: "failed" }];
  assert.deepEqual(guidesNote(view({ state: "running", services })), { text: "Fetching 2 of 4" });
});
