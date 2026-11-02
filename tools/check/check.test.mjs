import assert from "node:assert/strict";
import { test } from "node:test";

import { chosen, line, passed } from "./check.mjs";

test("cargo's test counts add up", () => {
  const output = "test result: ok. 3 passed; 0 failed\ntest result: ok. 4 passed; 0 failed\n";
  assert.equal(passed(output), 7);
});

test("node's count is read, and no count is null", () => {
  assert.equal(passed("ℹ pass 26\nℹ fail 0\n"), 26);
  assert.equal(passed("Finished dev"), null);
});

test("fast leaves out only the slow step", () => {
  assert.equal(chosen(["--fast"]).length, chosen([]).length - 1);
  assert.ok(!chosen(["--fast"]).some((step) => step.name === "rust tests"));
});

test("a line says what happened", () => {
  assert.equal(line("build", true, 4, null), "ok   build (4s)");
  assert.equal(line("rust tests", false, 90, 12), "FAIL rust tests (90s, 12 passed)");
});
