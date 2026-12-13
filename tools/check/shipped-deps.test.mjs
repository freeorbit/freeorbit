import assert from "node:assert/strict";
import { test } from "node:test";

import { isTestOnly, testOnlyIn } from "./shipped-deps.mjs";

test("test-data and scenario-test crates are test-only, app crates are not", () => {
  assert.ok(isTestOnly("freeorbit-testdata"));
  assert.ok(isTestOnly("freeorbit-testdata-base"));
  assert.ok(isTestOnly("freeorbit-testdata-uplink"));
  assert.ok(isTestOnly("freeorbit-uplink-scenario-tests"));
  assert.ok(!isTestOnly("freeorbit-uplink"));
  assert.ok(!isTestOnly("freeorbit-builtin-plugins"));
  assert.ok(!isTestOnly("tempfile"));
});

test("a tree's test-only crates are named once each", () => {
  const tree = [
    "freeorbit-desktop v0.3.1 (/repo/apps/desktop/src-tauri)",
    "freeorbit-core v0.3.1 (/repo/crates/core)",
    "freeorbit-testdata-base v0.3.1 (/repo/testdata/base)",
    "freeorbit-testdata-base v0.3.1 (/repo/testdata/base) (*)",
    "freeorbit-downlink-scenario-tests v0.3.1 (/repo/plugins/downlink/testdata/scenario-tests)",
    "",
  ];
  assert.deepEqual(testOnlyIn(tree), ["freeorbit-downlink-scenario-tests", "freeorbit-testdata-base"]);
  assert.deepEqual(testOnlyIn(tree.slice(0, 2)), []);
});
