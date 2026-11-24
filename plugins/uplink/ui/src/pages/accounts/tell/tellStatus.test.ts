import assert from "node:assert/strict";
import { test } from "node:test";

import type { Person, TellSummary } from "@freeorbit/plugin-client";

import { resultsAfterRead, retryLabel, tellResults, tellStatus } from "./tellStatus.ts";

const summary = (picked: number, pending: number, byHand = false, nobody = false): TellSummary => ({
  nobody,
  picked,
  pending,
  byHand,
  oldAddress: null,
});

test("nothing loaded says nothing", () => {
  assert.equal(tellStatus(null), "");
});

test("the label follows the picks and the results", () => {
  assert.equal(tellStatus(summary(0, 0)), "Not started");
  assert.equal(tellStatus(summary(1, 1)), "1 picked");
  assert.equal(tellStatus(summary(3, 1)), "2 of 3 sent");
  assert.equal(tellStatus(summary(0, 0, false, true)), "Done");
  assert.equal(tellStatus(summary(2, 0, true)), "2 of 2 told");
});

const person = (name: string, picked: boolean, outcome: Person["outcome"]): Person => ({
  name,
  email: `${name.toLowerCase()}@example.org`,
  picked,
  outcome,
  message: outcome === "failed" ? "The server asked to try again later." : "",
});

// After a send with failures, one person picked since and one a paused send
// did not reach: Retry sends to all four left, so it must say four (UI-031, D-GM-180).
const afterFailures = [
  person("Ada", true, "sent"),
  person("Zoe", true, "failed"),
  person("Hanako", true, "failed"),
  person("Ola", true, null),
  person("Jurgen", true, null),
  person("Kim", false, null),
];

test("Results counts everyone a retry sends to, not only the failed (UI-031, D-GM-180)", () => {
  const results = tellResults(afterFailures);
  assert.deepEqual(
    results.left.map((p) => p.name),
    ["Zoe", "Hanako", "Ola", "Jurgen"],
  );
  assert.equal(results.failed.length, 2);
  assert.equal(results.sent.length, 1);
  assert.equal(retryLabel(results.failed.length, results.left.length), "Send to the 4 left");
  assert.equal(retryLabel(2, 2), "Retry the 2");
});

test("only the tab's first read opens Results, so Tell more people stays put (ERR-084)", () => {
  assert.equal(resultsAfterRead(false, true, afterFailures), true);
  assert.equal(resultsAfterRead(false, false, afterFailures), false);
  assert.equal(resultsAfterRead(true, false, afterFailures), true);
  assert.equal(resultsAfterRead(false, true, [person("Ada", true, "sent")]), false);
});
