import assert from "node:assert/strict";
import { test } from "node:test";

import type { FoundService } from "@freeorbit/plugin-client";

import { groupRows, leadGroup, matchesFilter, nextRow, sortRows } from "./checklistRows.ts";

const row = (name: string, categoryId: string, groupPosition: number, position: number, status = "todo") =>
  ({ name, organization: name, categoryId, category: categoryId, groupPosition, position, status }) as FoundService;

test("rows sort by group, then position, then name", () => {
  const sorted = sortRows([row("B", "x", 1, 0), row("D", "y", 0, 1), row("C", "y", 0, 0), row("A", "x", 1, 0)]);
  assert.deepEqual(sorted.map((item) => item.name), ["C", "D", "A", "B"]);
});

test("each filter narrows only when it is not all", () => {
  const item = row("A", "finance", 0, 0, "done");
  assert.equal(matchesFilter(item, "all", "all"), true);
  assert.equal(matchesFilter(item, "finance", "done"), true);
  assert.equal(matchesFilter(item, "health", "all"), false);
  assert.equal(matchesFilter(item, "all", "todo"), false);
});

test("rows gather into a group per run of one category", () => {
  const groups = groupRows([row("A", "x", 0, 0), row("B", "x", 0, 1), row("C", "y", 1, 0)]);
  assert.deepEqual(groups.map((group) => [group.id, group.rows.length]), [["x", 2], ["y", 1]]);
});

test("only the suggested order leads with a priority group", () => {
  const groups = groupRows([row("A", "shopping", 0, 0), row("B", "health", 1, 0), row("C", "finance", 2, 0)]);
  assert.equal(leadGroup(groups, "suggested")?.id, "health");
  assert.equal(leadGroup(groups, "yours"), undefined);
  assert.equal(leadGroup(groupRows([row("A", "shopping", 0, 0)]), "suggested"), undefined);
});

test("Next wraps after the last, and reopens a service left alone by the filter", () => {
  const rows = [row("A", "x", 0, 0), row("B", "x", 0, 1)];
  assert.equal(nextRow(rows, 0)?.name, "B");
  assert.equal(nextRow(rows, 1)?.name, "A");
  assert.equal(nextRow([rows[0]], 0)?.name, "A");
  assert.equal(nextRow([], -1), undefined);
});
