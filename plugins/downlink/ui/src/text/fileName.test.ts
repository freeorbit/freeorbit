import assert from "node:assert/strict";
import { test } from "node:test";

import { safeFileName } from "./fileName.ts";

test("a company name cannot pick the folder or hide the file (SEC-088)", () => {
  assert.equal(safeFileName("x/../../../tmp/y"), "x-..-..-..-tmp-y");
  assert.equal(safeFileName("..hidden"), "hidden");
  assert.equal(safeFileName("C:\\Windows"), "C--Windows");
  assert.equal(safeFileName("Bright Kettle"), "Bright Kettle");
  assert.equal(safeFileName(" ... "), "Downlink");
});
