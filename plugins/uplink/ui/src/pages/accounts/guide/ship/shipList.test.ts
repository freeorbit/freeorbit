import assert from "node:assert/strict";
import { test } from "node:test";

import type { ShipPreview, ShipRow } from "@freeorbit/plugin-client/dev-bindings";

import { changeState, dayLabel, firstTicks, folderOf, matchingCount, rowLine, shownRows } from "./shipList.ts";

function preview(over: Partial<ShipPreview>): ShipPreview {
  return {
    organization: "lumen.test",
    name: "Lumen",
    fileName: "lumen.toml",
    path: "plugins/uplink/data/services/lumen.toml",
    before: "old",
    after: "new",
    change: "changed",
    checked: "2026-11-13",
    source: "run",
    edited: false,
    leftOut: [],
    offSite: [],
    ...over,
  };
}

function row(organization: string, over: Partial<ShipPreview> | null): ShipRow {
  return {
    organization,
    name: organization,
    category: "Work",
    tasks: ["Change email"],
    preview: over ? preview({ organization, ...over }) : null,
    problem: over ? null : "Put it in a category before adding it.",
  };
}

// GM-41.22: each row says where its guide came from.
test("names a row's source, an edit since, and what stays here", () => {
  assert.equal(rowLine(row("a", {})), "Change email · Guides run");
  assert.equal(rowLine(row("b", { source: "panel", edited: true })), "Change email · Side panel, edited since");
  assert.equal(
    rowLine(row("c", { change: "new", leftOut: ["Delete account"] })),
    "Change email · Guides run · not in our catalog · Delete account stays here",
  );
});

// GM-41.20: a side-panel guide's date is the day it was saved.
test("says Saved for a side-panel guide", () => {
  assert.match(dayLabel(preview({ source: "panel", checked: "2026-11-19" })), /^Saved /);
  assert.match(dayLabel(preview({})), /^Checked /);
});

// GM-41.16: rows that still match ours are counted and shown on one tick.
test("leaves date-only rows out until asked, and ticks none of them", () => {
  const rows = [row("a", {}), row("b", { change: "date-only" }), row("c", null)];
  assert.deepEqual(shownRows(rows, false).map((r) => r.organization), ["a", "c"]);
  assert.equal(shownRows(rows, true).length, 3);
  assert.equal(matchingCount(rows), 1);
  assert.deepEqual([...firstTicks(rows)], ["a"]);
});

// MOD-275, MOD-276: the folder comes from the file's path, and a new file
// shows as done, any other change as waiting.
test("takes the folder from the path and the status from the change", () => {
  assert.equal(folderOf("plugins/uplink/data/services/lumen.toml"), "plugins/uplink/data/services");
  assert.equal(changeState("new"), "done");
  assert.equal(changeState("changed"), "waiting");
  assert.equal(changeState("date-only"), "waiting");
});
