import assert from "node:assert/strict";
import { test } from "node:test";

import { screensFor, suggest, suggestPass } from "./scope.mjs";

const places = {
  "app-catalog": "#/catalog",
  "app-settings": "#/settings",
  "gmail-move-ready": "degoogle-gmail|move",
  "gmail-move-paused": "degoogle-gmail|move",
  "gmail-scan-complete": "degoogle-gmail|accounts",
};
const PAGE = "plugins/degoogle-gmail/ui/src/pages/move/Followup.tsx";

test("no UI file means no question", () => {
  const found = suggest(["crates/core/src/lib.rs", "docs/x.md", "plugins/degoogle-gmail/backend/src/lib.rs"], [], places);
  assert.equal(found.ask, false);
});

test("a test file is not a UI change", () => {
  assert.equal(suggest(["apps/desktop/src/shell/panelNotes.test.ts"], [], places).ask, false);
});

test("a plugin part reaches the scenarios that open on it", () => {
  assert.deepEqual(screensFor(PAGE, places), ["gmail-move-ready", "gmail-move-paused"]);
});

test("an app route reaches its screen, by name", () => {
  assert.deepEqual(screensFor("apps/desktop/src/routes/settings/Settings.tsx", places), ["app-settings"]);
  assert.deepEqual(screensFor("apps/desktop/src/routes/Catalog.tsx", places), ["app-catalog"]);
});

test("a file a whole plugin shares reaches all of its screens", () => {
  const reached = screensFor("plugins/degoogle-gmail/ui/src/StepHelp.tsx", places);
  assert.equal(reached.length, 3);
});

test("a shared file means every screen, and says which file", () => {
  const found = suggest(["packages/ui-kit/src/tokens.css", PAGE], [], places);
  assert.equal(found.full, true);
  assert.match(found.why, /tokens\.css/);
});

test("with no scenario on a changed page, it says so and suggests nothing", () => {
  const found = suggest(["plugins/degoogle-gmail/ui/src/pages/finish/Finish.tsx"], [], places);
  assert.equal(found.ask, false);
  assert.match(found.why, /app-testing/);
});

test("before any sweep the whole set is suggested, with the reason", () => {
  const found = suggest([PAGE], [], null);
  assert.equal(found.full, true);
  assert.match(found.why, /--places/);
});

test("the look follows what kind of change it is", () => {
  assert.equal(suggestPass([PAGE], [PAGE]).pass, "both");
  assert.equal(suggestPass(["plugins/a/ui/src/pages/move/Move.module.css"], []).pass, "stress");
  assert.equal(suggestPass([PAGE], []).pass, "default");
});
