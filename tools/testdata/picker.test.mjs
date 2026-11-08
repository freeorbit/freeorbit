import assert from "node:assert/strict";
import { test } from "node:test";

import { parseReach } from "freeorbit-workflow/lib/screens/list.mjs";
import { placeOf } from "../design/screen-scope.mjs";
import { filterGroups, flatten, groupScenarios, partName, view } from "./picker.mjs";

const screens = [
  { name: "gm-prepare", framed: true, section: "Prepare", reach: "gmail-picked › go #/plugins/uplink/prepare" },
  { name: "gm-ai-panel", framed: true, section: "Assistant", reach: "gmail-model › go #/plugins/uplink/prepare" },
  { name: "gm-prepare-ai", framed: true, section: "Assistant", reach: "gmail-picked › go #/plugins/uplink/prepare" },
  { name: "gmail-scan-tiny", framed: false, section: "Screens with no frame", reach: "gmail-scan-tiny › go #/plugins/uplink/accounts" },
  { name: "gm-cloud", framed: true, section: "Assistant", reach: "none: later" },
];
const scenarios = ["gmail-picked", "gmail-model", "gmail-scan-tiny", "gmail-lost"].map((id) => ({ id, about: `About ${id}` }));

test("a scenario goes under its first framed section, else the part its row opens", () => {
  const groups = groupScenarios(scenarios, screens, placeOf, parseReach);
  assert.deepEqual(
    groups.map((group) => [group.name, group.items.map((item) => item.id)]),
    [["Prepare", ["gmail-picked"]], ["Assistant", ["gmail-model"]], ["Accounts", ["gmail-scan-tiny"]], ["Other", ["gmail-lost"]]],
  );
});

test("a place reads as a heading", () => {
  assert.equal(partName("uplink|prepare"), "Prepare");
  assert.equal(partName("#/settings"), "Settings");
  assert.equal(partName(null), null);
});

test("the filter keeps items holding every word, and drops empty groups", () => {
  const groups = groupScenarios(scenarios, screens, placeOf, parseReach);
  const text = (item) => `${item.id} ${item.about}`;
  assert.deepEqual(flatten(filterGroups(groups, "SCAN tiny", text)).map((item) => item.id), ["gmail-scan-tiny"]);
  assert.deepEqual(filterGroups(groups, "nothing like it", text), []);
  assert.equal(flatten(filterGroups(groups, "", text)).length, 4);
});

test("the view marks the cursor and keeps it in a short window", () => {
  const items = Array.from({ length: 40 }, (_, i) => ({ id: `s-${i}` }));
  const lines = view({ title: "Which?", groups: [{ name: "All", items }], query: "s", cursor: 30, height: 12, line: (item) => item.id });
  assert.equal(lines.length, 12);
  assert.ok(lines.some((line) => line.includes("> s-30")));
  assert.ok(!lines.some((line) => line.includes("s-0 ") || line.endsWith(" s-0")));
  const empty = view({ title: "Which?", groups: [], query: "zz", cursor: 0, height: 12, line: String });
  assert.ok(empty.some((line) => line.includes("Nothing matches")));
});
