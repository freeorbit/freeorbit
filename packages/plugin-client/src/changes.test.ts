import assert from "node:assert/strict";
import { test } from "node:test";

import { CHAT_GAP_MS, GAP_MS, gapFor, pluginChat, pluginJobs, touches } from "./changes.ts";

// D-APP-081: a page refetches only for the data it shows.
test("a batch touches a watch on its plugin, its tables, or any table", () => {
  const scan = [{ plugin: "uplink", tables: ["found_service"] }];
  assert.ok(touches(scan, [{ plugin: "uplink" }]));
  assert.ok(touches(scan, [{ plugin: "uplink", tables: ["found_service", "service_status"] }]));
  assert.ok(!touches(scan, [{ plugin: "uplink", tables: ["contact"] }]));
  assert.ok(!touches(scan, [{ plugin: "downlink" }]));
  assert.ok(touches([{ plugin: "uplink", tables: ["*"] }], [{ plugin: "uplink", tables: ["contact"] }]));
  assert.ok(touches([{ plugin: "app", tables: ["job"] }], [{ plugin: "uplink" }, { plugin: "app", tables: ["job"] }]));
});

// PERF-029: a chat alone is read again within 100 ms of its words; anything
// else keeps the half-second gap.
test("a chat watch reads again sooner than a data watch", () => {
  assert.equal(gapFor([pluginChat("uplink")]), CHAT_GAP_MS);
  assert.ok(CHAT_GAP_MS < 100);
  assert.equal(gapFor(pluginJobs("uplink")), GAP_MS);
  assert.equal(gapFor([pluginChat("uplink"), { plugin: "uplink" }]), GAP_MS);
  assert.equal(gapFor([]), GAP_MS);
});
