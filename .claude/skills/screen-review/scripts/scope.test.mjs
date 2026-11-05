import assert from "node:assert/strict";
import { test } from "node:test";

import { screensFor, suggest } from "./scope.mjs";

const where = {
  "app-catalog": "#/catalog",
  "app-settings": "#/settings",
  "gm-move": "uplink|move",
  "gmail-move-paused": "uplink|move",
  "gm-accounts": "uplink|accounts",
  "dr-overview": "downlink|overview",
};
const PAGE = "plugins/uplink/ui/src/pages/move/Followup.tsx";

test("no UI file and no frame means no screen", () => {
  assert.deepEqual(suggest(["crates/core/src/lib.rs", "docs/x.md", "plugins/uplink/backend/src/lib.rs"], where).screens, []);
});

test("a test file is not a UI change", () => {
  assert.deepEqual(screensFor("apps/desktop/src/shell/panelNotes.test.ts", where), []);
});

test("a plugin part reaches the screens that open on it", () => {
  assert.deepEqual(screensFor(PAGE, where), ["gm-move", "gmail-move-paused"]);
});

test("an app route reaches its screen, by name", () => {
  assert.deepEqual(screensFor("apps/desktop/src/routes/settings/Settings.tsx", where), ["app-settings"]);
  assert.deepEqual(screensFor("apps/desktop/src/routes/Catalog.tsx", where), ["app-catalog"]);
});

test("a file a whole plugin shares reaches all of its screens", () => {
  assert.equal(screensFor("plugins/uplink/ui/src/StepHelp.tsx", where).length, 3);
});

test("a changed frame reaches its own screen, so a redrawn design is checked even when no code changed", () => {
  assert.deepEqual(screensFor("docs/design/frames/downlink/dr-overview.html", where), ["dr-overview"]);
  assert.deepEqual(screensFor("docs/design/review/downlink/dr-overview.png", where), ["dr-overview"]);
});

test("a shared file or the shared frame styles reach every screen, and say which file", () => {
  const found = suggest(["packages/ui-kit/src/tokens.css", PAGE], where);
  assert.equal(found.screens.length, Object.keys(where).length);
  assert.match(found.why, /tokens\.css/);
  assert.equal(screensFor("docs/design/frames/shared/frame.css", where), null);
});
