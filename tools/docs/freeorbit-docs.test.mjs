import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { merge } from "freeorbit-workflow/lib/config.mjs";
import { DEFAULTS } from "freeorbit-workflow/lib/defaults.mjs";
import { storyboard } from "freeorbit-workflow/lib/design/storyboard.mjs";
import { checks, status } from "./freeorbit-docs.mjs";

const CONFIG = merge(DEFAULTS, { areas: [{ id: "app", prefix: "APP", docs: "docs/app" }] });
const LIST = "docs/app/design/screens.md";
const BOARD = "docs/design/review/app/storyboard.md";
const SCREENS = [
  "# App screens",
  "",
  "## Home",
  "",
  "| Frame | Stories | Reach | Caption |",
  "| --- | --- | --- | --- |",
  "| `home` | APP-01 | `home` | The home screen |",
  "| `ghost` | APP-01 | none, 99: later | A row with no frame |",
  "",
].join("\n");

/** A fake project: the tracked paths, their texts, and a root holding the storyboard when given. */
function fake(tracked, texts, board) {
  const root = mkdtempSync(join(tmpdir(), "freeorbit-docs-"));
  if (board !== undefined) {
    mkdirSync(join(root, "docs/design/review/app"), { recursive: true });
    writeFileSync(join(root, BOARD), board);
  }
  return { root, config: CONFIG, tracked, files: (path) => texts[path] ?? (path === BOARD ? board : "") };
}

test("each frame problem is named: missing picture, wrong folder, no row, no frame, stale storyboard", () => {
  const tracked = [LIST, "docs/design/frames/app/other/home.html", "docs/design/frames/app/home/stray.html"];
  assert.deepEqual(checks(fake(tracked, { [LIST]: SCREENS })), [
    'docs/design/frames/app/other/home.html: belongs in docs/design/frames/app/home/, under its section "Home"',
    "docs/design/review/app/home/home.png: missing, run pnpm design:render home",
    `${LIST}: no row for stray`,
    `${LIST}: no frame ghost`,
    `${BOARD}: out of date, run pnpm design:storyboard`,
  ]);
});

test("a frame in its folder, with its picture and an up-to-date storyboard, leaves only the row with no frame", () => {
  const tracked = [LIST, "docs/design/frames/app/home/home.html", "docs/design/review/app/home/home.png"];
  const board = storyboard(CONFIG, "app", LIST, SCREENS);
  assert.deepEqual(checks(fake(tracked, { [LIST]: SCREENS }, board)), [`${LIST}: no frame ghost`]);
});

test("the Screens line counts reached frames, and a project with no screen list has none", () => {
  const [line] = status(fake([LIST], { [LIST]: SCREENS }));
  assert.match(line, /^ {2}Screens: .*1 of 2 frames reached/);
  assert.deepEqual(status(fake([], {})), []);
});
