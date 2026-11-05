import assert from "node:assert/strict";
import { test } from "node:test";

import { scanNote, tellNote } from "./tabLabels.ts";

test("tabs show a status with its icon, or a plain count, as the frames draw them", () => {
  assert.deepEqual(scanNote("running", 48, 100), { text: "48%" });
  assert.deepEqual(scanNote("done", 10, 10), { text: "Done", state: "done" });
  assert.equal(scanNote("need-archive", 0, 0), null);
  assert.deepEqual(tellNote("Not started"), { text: "Not started", state: "none" });
  assert.deepEqual(tellNote("12 picked"), { text: "12 picked" });
  assert.equal(tellNote(""), null);
});
