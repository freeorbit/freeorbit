import assert from "node:assert/strict";
import { test } from "node:test";

import { scenarioArgs, testEnv } from "./app-hooks.mjs";

test("a scenario needs --fresh, never --real, and a name", () => {
  assert.deepEqual(scenarioArgs(["--fresh", "--scenario", "gmail-fresh"]), { scenario: "gmail-fresh", cache: null });
  assert.deepEqual(scenarioArgs(["--fresh"]), { scenario: null, cache: null });
  assert.throws(() => scenarioArgs(["--scenario", "gmail-fresh"]), /needs --fresh/);
  assert.throws(() => scenarioArgs(["--fresh", "--real", "--scenario", "gmail-fresh"]), /cannot use --real/);
  assert.throws(() => scenarioArgs(["--fresh", "--scenario"]), /usage: start --fresh --scenario/);
  assert.throws(() => scenarioArgs(["--fresh", "--scenario", "--size"]), /usage: start --fresh --scenario/);
  assert.throws(() => scenarioArgs(["--virtual"]), /--virtual was removed/);
  assert.equal(scenarioArgs(["--fresh", "--scenario", "a", "--cache", "/c"]).cache, "/c");
});

test("only FREEORBIT_ settings from test-env.json reach the app, as strings", () => {
  assert.deepEqual(testEnv({ FREEORBIT_TEST_STAND_IN: true, FREEORBIT_UPDATE_FEED: "http://127.0.0.1:11435/feed", PATH: "/evil", freeorbit_x: "1" }), {
    FREEORBIT_TEST_STAND_IN: "true",
    FREEORBIT_UPDATE_FEED: "http://127.0.0.1:11435/feed",
  });
});
