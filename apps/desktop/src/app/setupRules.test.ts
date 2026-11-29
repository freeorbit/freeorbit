import assert from "node:assert/strict";
import { test } from "node:test";

import { needsSetup, openingStep } from "./setupRules.ts";

test("a setup opens where it was left, or on Look (APP-46.12)", () => {
  assert.equal(openingStep(null), "look");
  assert.equal(openingStep(undefined), "look");
  assert.equal(openingStep("updates"), "updates");
  assert.equal(openingStep("done"), "look", "a done setup opened at /setup starts at Look");
});

test("a launch goes to the setup only after the promise and until it is done (APP-46.1)", () => {
  const cases: [boolean, Parameters<typeof needsSetup>[1], string, boolean][] = [
    [false, null, "/catalog", false],
    [true, null, "/catalog", true],
    [true, "comfort", "/settings", true],
    [true, "comfort", "/setup", false],
    [true, null, "/setup/again", false],
    [true, "done", "/catalog", false],
  ];
  for (const [accepted, saved, path, want] of cases) assert.equal(needsSetup(accepted, saved, path), want, `${accepted} ${saved} ${path}`);
});
