import assert from "node:assert/strict";
import { test } from "node:test";

import { reminder } from "./spec-reminder.mjs";

test("a UI file names its spec, and any other file names nothing", () => {
  assert.match(reminder("packages/ui-kit/src/controls/Button/Button.module.css"), /Button is specified in docs\/design\/pieces\/controls\.md/);
  assert.match(reminder("packages/ui-kit/src/layout/Box/Box.tsx"), /pieces\/layout\.md/);
  assert.match(reminder("packages/ui-kit/src/tokens.css"), /theming\.md/);
  assert.match(reminder("apps/desktop/src/shell/Shell.module.css"), /pieces\/shell\.md/);
  assert.match(reminder("plugins/uplink/ui/src/pages/move/MoveSteps.module.css"), /draws none of its own/);
  assert.match(reminder("docs/design/frames/uplink/move/gm-move.html"), /a frame is built from the pieces/);
  assert.match(reminder("docs/design/frames/shared/kit.css"), /this file is generated/);
  assert.match(reminder("docs/design/frames/shared/pages.css"), /this file is generated/);
  assert.match(reminder("docs/design/frames/app/gallery/app-gallery-buttons.html"), /this file is generated/);
  assert.equal(reminder("plugins/uplink/backend/src/lib.rs"), null);
  assert.equal(reminder("docs/design/gaps.md"), null);
});
