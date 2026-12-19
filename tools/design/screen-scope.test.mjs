import assert from "node:assert/strict";
import { test } from "node:test";

import { changedLists as lists, entriesOf, importGraph, importers, importUses, placeOf, reachOfFile, screenReach } from "./screen-scope.mjs";
import { parseReach } from "freeorbit-workflow/features/docs/lib/screens.mjs";

// A small repo: a shell, two Uplink parts, an app route, and ui-kit behind a barrel.
const files = new Map([
  ["apps/desktop/src/shell/Shell.tsx", 'import { Icon } from "@freeorbit/ui-kit";\nimport { Panel } from "./Panel.tsx";'],
  ["apps/desktop/src/shell/Panel.tsx", 'import { Guide } from "@freeorbit/ui-kit";\nimport { Card } from "./Card.tsx";\nimport styles from "./Panel.module.css";'],
  ["apps/desktop/src/shell/Panel.module.css", ""],
  ["apps/desktop/src/shell/Card.tsx", ""],
  ["apps/desktop/src/router.tsx", 'import { Part } from "./routes/PluginPart.tsx";'],
  ["apps/desktop/src/routes/PluginPart.tsx", ""],
  ["apps/desktop/src/routes/settings/Settings.tsx", 'import { Switch } from "@freeorbit/ui-kit";'],
  ["apps/desktop/src/gallery/sheets.ts", 'import { Card } from "../shell/Card.tsx";\nimport { Switch } from "@freeorbit/ui-kit";'],
  ["packages/ui-kit/src/index.ts", 'export { Icon } from "./Icon.tsx";\nexport { Guide } from "./Guide.tsx";\nexport { Switch } from "./Switch.tsx";\nexport { Pill, type PillTone } from "./Pill.tsx";'],
  ["packages/ui-kit/src/Icon.tsx", ""],
  ["packages/ui-kit/src/Guide.tsx", ""],
  ["packages/ui-kit/src/Switch.tsx", ""],
  ["packages/ui-kit/src/Pill.tsx", ""],
  ["packages/ui-kit/src/tokens.css", ""],
  ["plugins/uplink/ui/src/StepHelp.tsx", ""],
  ["plugins/uplink/ui/src/index.ts", ""],
  ["plugins/uplink/ui/src/pages/move/Move.tsx", 'import { StepHelp } from "../../StepHelp.tsx";\nimport { Pill } from "@freeorbit/ui-kit";\nimport type { PillTone } from "@freeorbit/ui-kit";'],
  ["plugins/uplink/ui/src/pages/accounts/Accounts.tsx", 'import { StepHelp } from "../../StepHelp.tsx";\nimport { Guide } from "@freeorbit/ui-kit";\nimport { send } from "./send";'],
  ["plugins/uplink/ui/src/pages/accounts/send.ts", ""],
]);
const packages = { "@freeorbit/ui-kit": "packages/ui-kit/src/index.ts" };
const screens = [
  { name: "gm-move", reach: "gmail-setup-file-address-set › go #/plugins/uplink/move" },
  { name: "gmail-move-copy-paused", reach: "gmail-move-copy-paused › go #/plugins/uplink/move" },
  { name: "gm-accounts", reach: "gmail-updates-midway › go #/plugins/uplink/accounts" },
  { name: "app-settings", reach: "gmail-fresh › go #/settings" },
  { name: "app-gallery-switch", reach: "gmail-fresh › go #/gallery/switch" },
];
const graph = importGraph(files, packages);
const reach = screenReach(screens, files, graph);
const by = importers(graph);
const of = (path) => reachOfFile(path, reach, by);

test("a page's own file is light, for the screens that open on it", () => {
  assert.deepEqual(of("plugins/uplink/ui/src/pages/move/Move.tsx"), { kind: "light", names: ["gm-move", "gmail-move-copy-paused"] });
  assert.deepEqual(of("plugins/uplink/ui/src/pages/accounts/send.ts").names, ["gm-accounts"], "an import with no extension");
});

test("a ui-kit piece reaches only the pages that import it, through the barrel", () => {
  assert.deepEqual(of("packages/ui-kit/src/Switch.tsx"), { kind: "light", names: ["app-settings", "app-gallery-switch"] });
  assert.deepEqual(of("packages/ui-kit/src/Pill.tsx").names, ["gm-move", "gmail-move-copy-paused"]);
});

test("a file shared by two places is deep", () => {
  assert.deepEqual(of("plugins/uplink/ui/src/StepHelp.tsx"), { kind: "deep", names: ["gm-move", "gmail-move-copy-paused", "gm-accounts"] });
});

test("the generated shared files reach no screen, and frame.css reaches every one", () => {
  for (const name of ["pieces.html", "kit.css", "pages.css"]) assert.equal(of(`docs/design/frames/shared/${name}`), null, name);
  assert.equal(of("docs/design/frames/shared/frame.css").kind, "deep", "the hand-written shared style still reaches every screen");
});

test("a page's change with the stylesheets rebuilt from it stays that page's", () => {
  const changed = ["plugins/uplink/ui/src/pages/accounts/send.ts", "docs/design/frames/shared/kit.css", "docs/design/frames/shared/pages.css"];
  const { light, deep } = lists(changed, reach, by);
  assert.deepEqual([...light.keys()], ["gm-accounts"]);
  assert.equal(deep.size, 0);
});

test("the shell, its direct imports, and the tokens reach every screen", () => {
  for (const path of ["apps/desktop/src/shell/Shell.tsx", "packages/ui-kit/src/Icon.tsx", "apps/desktop/src/shell/Panel.module.css", "packages/ui-kit/src/tokens.css"]) {
    assert.equal(of(path).names.length, screens.length, path);
    assert.equal(of(path).kind, "deep", path);
  }
});

test("what an overlay imports reaches its pages only, or every screen through its importer", () => {
  assert.deepEqual(of("packages/ui-kit/src/Guide.tsx").names, ["gm-accounts"], "not every screen through the panel");
  assert.equal(of("apps/desktop/src/shell/Card.tsx").names.length, screens.length, "a card in the panel takes the panel's reach");
});

test("an app file no page reaches, such as the part wrapper, reaches every screen", () => {
  assert.equal(of("apps/desktop/src/routes/PluginPart.tsx").names.length, screens.length);
});

test("a frame reaches its own screen, and tests and bindings reach none", () => {
  assert.deepEqual(of("docs/design/frames/uplink/move/gm-move.html"), { kind: "light", names: ["gm-move"] });
  assert.deepEqual(of("docs/design/review/uplink/move/gm-move.png"), { kind: "light", names: ["gm-move"] });
  assert.equal(of("plugins/uplink/ui/src/pages/move/Move.test.ts"), null);
  assert.equal(of("apps/desktop/src/permissionLines.test.ts"), null, "an app test file is not an app file");
  assert.equal(of("packages/plugin-client/src/bindings.ts"), null);
  assert.equal(of("crates/core/src/lib.rs"), null);
});

test("a screen on both lists is on the deep one only", () => {
  const found = lists(["plugins/uplink/ui/src/pages/move/Move.tsx", "plugins/uplink/ui/src/StepHelp.tsx"], reach, by);
  assert.deepEqual([...found.light.keys()], []);
  assert.deepEqual([...found.deep.keys()].sort(), ["gm-accounts", "gm-move", "gmail-move-copy-paused"]);
});

test("a screen opens where its Reach's first go goes", () => {
  assert.equal(placeOf(parseReach("downlink-gb-in-flight › go #/plugins/downlink/requests › click \"Bright Kettle\"")), "downlink|requests");
  assert.equal(placeOf(parseReach("downlink-gb-in-flight › go #/plugins/downlink")), "downlink|overview");
  assert.equal(placeOf(parseReach("fresh › go #/settings")), "#/settings");
  assert.equal(placeOf(parseReach("fresh › click Next")), null);
});

test("a place opens on its own folder: the overview, a part, or an app route", () => {
  const layout = new Map(
    [
      "plugins/uplink/ui/src/pages/overview/Overview.tsx",
      "plugins/uplink/ui/src/pages/overview/overviewParts.ts",
      "plugins/uplink/ui/src/pages/move/Move.tsx",
      "apps/desktop/src/routes/first-run/FirstRun.tsx",
      "apps/desktop/src/routes/catalog/PluginDetail.tsx",
    ].map((path) => [path, ""]),
  );
  assert.deepEqual(entriesOf("uplink|overview", layout), [
    "plugins/uplink/ui/src/pages/overview/Overview.tsx",
    "plugins/uplink/ui/src/pages/overview/overviewParts.ts",
  ]);
  assert.deepEqual(entriesOf("uplink|move", layout), ["plugins/uplink/ui/src/pages/move/Move.tsx"]);
  assert.deepEqual(entriesOf("#/first-run", layout), ["apps/desktop/src/routes/first-run/FirstRun.tsx"]);
  assert.deepEqual(entriesOf("#/catalog", layout), ["apps/desktop/src/routes/catalog/PluginDetail.tsx"]);
});

test("the gallery adds its screens and takes none from the pages that show a file", () => {
  assert.deepEqual(of("apps/desktop/src/gallery/sheets.ts").names, ["app-gallery-switch"]);
  // A card inside the assistant panel still reaches every screen the panel does.
  assert.equal(of("apps/desktop/src/shell/Card.tsx").names.length, screens.length);
});

test("a name declared beside re-exports is found in the file that declares it", () => {
  const mixed = new Map([
    ["apps/desktop/src/app/support.tsx", 'export { LINKS } from "./links.ts";\nexport function useSupport() {}'],
    ["apps/desktop/src/app/links.ts", "export const LINKS = [];"],
    ["apps/desktop/src/shell/Shell.tsx", "import { useSupport } from '../app/support.tsx';"],
  ]);
  assert.ok(importGraph(mixed, {}).get("apps/desktop/src/shell/Shell.tsx").has("apps/desktop/src/app/support.tsx"), "single quotes too");
  assert.deepEqual([...importUses(mixed, {}).get("apps/desktop/src/app/support.tsx").get("apps/desktop/src/shell/Shell.tsx")], ["useSupport"]);
});

test("a renamed re-export leads the graph and the uses to the same declaring file", () => {
  const renamed = new Map([
    ["packages/ui-kit/src/index.ts", 'export { Line } from "./lines.ts";'],
    ["packages/ui-kit/src/lines.ts", 'export { Row as Line } from "./Rows.tsx";'],
    ["packages/ui-kit/src/Rows.tsx", "export function Row() {}"],
    ["apps/desktop/src/shell/Shell.tsx", 'import { Line } from "@freeorbit/ui-kit";'],
  ]);
  const packages = { "@freeorbit/ui-kit": "packages/ui-kit/src/index.ts" };
  assert.ok(importGraph(renamed, packages).get("apps/desktop/src/shell/Shell.tsx").has("packages/ui-kit/src/Rows.tsx"));
  assert.deepEqual([...importUses(renamed, packages).get("packages/ui-kit/src/Rows.tsx").get("apps/desktop/src/shell/Shell.tsx")], ["Row"]);
});
