import assert from "node:assert/strict";
import { test } from "node:test";

import { rowMarks } from "./rowMarks.ts";

const base = {
  guide: "ours" as const,
  categorySource: "list" as const,
  suggested: "change-email" as const,
  categoryId: "finance",
  status: "todo" as const,
  added: false,
};

const names = (row: Parameters<typeof rowMarks>[0]) => rowMarks(row).map((mark) => mark.name);

// D-DS-151, D-DS-153: the guide and the category's source, each in its tone.
test("a row marks its guide and where its category came from", () => {
  assert.deepEqual(
    rowMarks(base).map((mark) => [mark.name, mark.tone]),
    [
      ["guideOurs", "done"],
      ["sourceList", "done"],
    ],
  );
});

// D-DS-152: a task mark only where it differs from the category's own, and only while to do.
test("a task is marked only when it differs from the category's", () => {
  assert.equal(rowMarks({ ...base, suggested: "unsubscribe" })[0].label, "Unsubscribe suggested");
  assert.ok(!names({ ...base, categoryId: "newsletters", suggested: "unsubscribe" }).includes("taskUnsubscribe"));
  assert.ok(!names({ ...base, suggested: "delete-account", status: "done" }).includes("taskDeleteAccount"));
});

// GM-14.10: an Unsorted row has no source mark; an added row has no guide mark.
test("a row leaves out what is not there", () => {
  assert.deepEqual(names({ ...base, categorySource: "none", guide: "none" }), ["guideNone"]);
  assert.deepEqual(names({ ...base, added: true, categorySource: "you" }), ["sourceYou"]);
});

// GM-16.21, D-GM-238: a row its unsubscribe link covers is not a gap, so it shows no guide mark.
test("a row covered by its unsubscribe link has no guide mark", () => {
  assert.deepEqual(names({ ...base, guide: "unsubscribe", categoryId: "shopping" }), ["sourceList"]);
  assert.deepEqual(names({ ...base, guide: "none", categoryId: "shopping" }), ["guideNone", "sourceList"]);
});
