import assert from "node:assert/strict";
import { test } from "node:test";

import { summary, testTimes } from "./test-times.mjs";

test("each test's time is read from libtest's JSON lines, skipping other output", () => {
  const output = [
    '{ "type": "suite", "event": "started", "test_count": 2 }',
    "a line a test printed",
    '{ "type": "test", "event": "started", "name": "a::one" }',
    '{ "type": "test", "name": "a::one", "event": "ok", "exec_time": 0.25 }',
    '{ "type": "test", "name": "a::two", "event": "failed", "exec_time": 6.5 }',
    '{ "type": "test", "name": "a::three", "event": "ignored" }',
  ].join("\n");
  assert.deepEqual(testTimes(output), [
    { name: "a::one", seconds: 0.25, ok: true },
    { name: "a::two", seconds: 6.5, ok: false },
  ]);
});

test("the slowest come first, and those over the budget are named", () => {
  const rows = [1, 7, 3, 9].map((seconds, at) => ({ name: `t${at}`, seconds }));
  const { slowest, over } = summary(rows, 2, 5);
  assert.deepEqual(slowest.map((r) => r.name), ["t3", "t1"]);
  assert.deepEqual(over.map((r) => r.name), ["t3", "t1"]);
});
