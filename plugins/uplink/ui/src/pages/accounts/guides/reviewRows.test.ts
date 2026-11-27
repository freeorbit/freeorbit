import assert from "node:assert/strict";
import { test } from "node:test";

import type { FoundReviewRow } from "@freeorbit/plugin-client";

import { byService, serviceLine } from "./reviewRows.ts";

const guide = (organization: string, task: string, label: string, run: number, warning: string | null = null): FoundReviewRow => ({
  organization,
  name: organization,
  task,
  label,
  run,
  found: `2026-11-${10 + run}`,
  steps: 3,
  sources: 1,
  warning,
});

// GM-40.1, D-GM-224: one row a service, under its newest run, with its tasks.
test("Review lists each service once, under its newest run", () => {
  const listed = byService([
    guide("northbank.test", "change-email", "Change email", 2),
    guide("shopfast.test", "change-email", "Change email", 2),
    guide("northbank.test", "other-emails", "Other emails", 2, "Other emails: not in its sources"),
    guide("northbank.test", "delete-account", "Delete account", 1),
  ]);
  assert.deepEqual(listed.map((s) => [s.organization, s.run, s.guides.length]), [
    ["northbank.test", 2, 3],
    ["shopfast.test", 2, 1],
  ]);
  assert.deepEqual(serviceLine(listed[0]!), {
    tasks: "Change email, Other emails, Delete account",
    warnings: ["Other emails: not in its sources"],
  });
});
