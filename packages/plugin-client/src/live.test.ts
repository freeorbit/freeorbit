import assert from "node:assert/strict";
import { test } from "node:test";

import { touches } from "./changes.ts";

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
