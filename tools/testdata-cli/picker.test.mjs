import assert from "node:assert/strict";
import { test } from "node:test";

import { parseReach } from "freeorbit-workflow/features/docs/lib/screens.mjs";
import { placeOf } from "../design/screen-scope.mjs";
import { groupScenarios, partName } from "./picker.mjs";

const screens = [
  { name: "gm-prepare", framed: true, section: "Prepare", reach: "gmail-picked › go #/plugins/uplink/prepare" },
  { name: "gm-ai-panel", framed: true, section: "Assistant", reach: "gmail-model › go #/plugins/uplink/prepare" },
  { name: "gm-prepare-ai", framed: true, section: "Assistant", reach: "gmail-picked › go #/plugins/uplink/prepare" },
  { name: "gmail-discover-ready", framed: false, section: "Screens with no frame", reach: "gmail-discover-ready › go #/plugins/uplink/accounts" },
  { name: "gm-cloud", framed: true, section: "Assistant", reach: "none: later" },
];
const scenarios = ["gmail-picked", "gmail-model", "gmail-discover-ready", "gmail-lost"].map((id) => ({ id, about: `About ${id}` }));

test("a scenario goes under its first framed section, else the part its row opens", () => {
  const groups = groupScenarios(scenarios, screens, placeOf, parseReach);
  assert.deepEqual(
    groups.map((group) => [group.name, group.items.map((item) => item.id)]),
    [["Prepare", ["gmail-picked"]], ["Assistant", ["gmail-model"]], ["Accounts", ["gmail-discover-ready"]], ["Other", ["gmail-lost"]]],
  );
});

test("a place reads as a heading", () => {
  assert.equal(partName("uplink|prepare"), "Prepare");
  assert.equal(partName("#/settings"), "Settings");
  assert.equal(partName(null), null);
});
