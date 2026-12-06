import assert from "node:assert/strict";
import { test } from "node:test";

import { importGraph, importers, screenReach, traceContext } from "./screen-scope.mjs";
import { cssNamed, diffLines, exportsReached, selectorClasses, traceLists } from "./screen-trace.mjs";

// A small repo: a shell, ui-kit rows behind a barrel with their own module,
// two Uplink parts that each use one of the rows, and the settings route.
const rowsCss = [".row {", "  padding: var(--space-2);", "}", "", ".text {", "  color: var(--color-muted);", "}", "", ".tone-quiet {", "  opacity: 0.6;", "}"].join("\n");
const rowsTsx = [
  'import styles from "./Rows.module.css";',
  "",
  "/** One row. */",
  "export function Row() {",
  "  return <li className={styles.row} />;",
  "}",
  "",
  "export function RowText({ tone }) {",
  "  return <span className={`${styles.text} ${styles[tone]}`} />;",
  "}",
  "",
  "export const ROW_GAP = 4;",
].join("\n");
const tokens = [":root {", "  --space-2: 8px;", "  --color-muted: #999;", "  --swatch-amber: #d6b27e;", "  --page-bg: #000;", "  --lane-width: 40px;", "}", "", "body {", "  margin: 0;", "  background: var(--page-bg);", "}"].join("\n");
const frameCss = [".lane {", "  gap: 4px;", "}"].join("\n");
const settingsCss = [".swatch {", "  background: var(--swatch-amber);", "}"].join("\n");
const files = new Map([
  ["apps/desktop/src/shell/Shell.tsx", 'import { Icon } from "@freeorbit/ui-kit";'],
  ["apps/desktop/src/routes/settings/Settings.tsx", 'import styles from "./Settings.module.css";\nexport function Settings() {\n  return <i className={styles.swatch} />;\n}'],
  ["apps/desktop/src/routes/settings/Settings.module.css", settingsCss],
  ["packages/ui-kit/src/index.ts", 'export { Icon } from "./Icon.tsx";\nexport { Row, RowText, ROW_GAP } from "./Rows.tsx";'],
  ["packages/ui-kit/src/Icon.tsx", "export function Icon() {\n  return <svg />;\n}"],
  ["packages/ui-kit/src/Rows.tsx", rowsTsx],
  ["packages/ui-kit/src/Rows.module.css", rowsCss],
  ["packages/ui-kit/src/tokens.css", tokens],
  ["plugins/uplink/ui/src/pages/move/Move.tsx", 'import { Row } from "@freeorbit/ui-kit";\nexport function Move() {\n  return <Row style={{ width: "var(--lane-width)" }} />;\n}'],
  ["plugins/uplink/ui/src/pages/accounts/Accounts.tsx", 'import { RowText } from "@freeorbit/ui-kit";\nexport function Accounts() {\n  return <RowText />;\n}'],
]);
const packages = { "@freeorbit/ui-kit": "packages/ui-kit/src/index.ts" };
const screens = [
  { name: "gm-move", reach: "fresh › go #/plugins/uplink/move" },
  { name: "gm-accounts", reach: "fresh › go #/plugins/uplink/accounts" },
  { name: "app-settings", reach: "fresh › go #/settings" },
];
// The frame.css change reads the frames' HTML, and frame.css reaches every screen.
const frames = new Map([["docs/design/frames/uplink/move/gm-move.html", '<div class="lane"></div>'], ["docs/design/frames/uplink/accounts/gm-accounts.html", "<div></div>"]]);
const texts = new Map([...files, ["docs/design/frames/shared/frame.css", frameCss]]);
const graph = importGraph(files, packages);
const reach = screenReach(screens, files, graph);
const by = importers(graph);

/**
 * The targeted list and untraced files when these files changed: each with
 * its changed lines, the same on both sides, or with `{ before, old, now }`.
 */
function traced(changes) {
  const ctx = traceContext({ root: "/nowhere", base: "base", files, packages, reach, by });
  ctx.changeOf = (path) => (Array.isArray(changes[path]) ? { before: texts.get(path), after: texts.get(path), old: changes[path], now: changes[path] } : { after: texts.get(path), ...changes[path] });
  ctx.frameDocs = () => frames;
  const { targeted, untraced } = traceLists(Object.keys(changes), ctx);
  return { names: [...targeted.keys()].sort(), untraced };
}

test("a changed class is traced to the screens whose pages use it", () => {
  assert.deepEqual(traced({ "packages/ui-kit/src/Rows.module.css": [6] }), { names: ["gm-accounts"], untraced: [] }, ".text is RowText's alone");
  assert.deepEqual(traced({ "packages/ui-kit/src/Rows.module.css": [10] }).names, ["gm-accounts"], "styles[tone] may be any class");
  assert.deepEqual(traced({ "packages/ui-kit/src/Rows.module.css": [2] }).names, ["gm-accounts", "gm-move"], "so .row is RowText's too");
});

test("a changed custom property is traced through the rules that read it", () => {
  assert.deepEqual(traced({ "packages/ui-kit/src/tokens.css": [4] }), { names: ["app-settings"], untraced: [] });
  assert.deepEqual(traced({ "packages/ui-kit/src/tokens.css": [3] }).names, ["gm-accounts"]);
  assert.deepEqual(traced({ "packages/ui-kit/src/tokens.css": [6] }).names, ["gm-move"], "a script that names the property");
  assert.deepEqual(traced({ "packages/ui-kit/src/tokens.css": [5] }).names, ["app-settings", "gm-accounts", "gm-move"], "the body reads it, on every screen");
});

test("a changed frame.css class is traced to the frames that use it", () => {
  assert.deepEqual(traced({ "docs/design/frames/shared/frame.css": [2] }), { names: ["gm-move"], untraced: [] });
});

test("a changed export is traced to the files that import it, through the barrel", () => {
  assert.deepEqual(traced({ "packages/ui-kit/src/Rows.tsx": [5] }).names, ["gm-move"]);
  assert.deepEqual(traced({ "packages/ui-kit/src/Rows.tsx": [12] }).names, [], "a constant no page imports reaches none");
  assert.deepEqual(traced({ "packages/ui-kit/src/Rows.tsx": [3] }).names, [], "a comment between statements changes nothing");
  const before = rowsTsx.split("\n").toSpliced(8, 0, "  const gone = 1;").join("\n");
  assert.deepEqual(traced({ "packages/ui-kit/src/Rows.tsx": { before, old: [9], now: [] } }).names, ["gm-accounts"], "a line taken out of RowText");
});

test("a file that cannot be traced is untraced, and adds no screen", () => {
  assert.deepEqual(traced({ "packages/ui-kit/src/tokens.css": [10] }), { names: [], untraced: ["packages/ui-kit/src/tokens.css"] }, "an element selector's rule");
  const failed = { before: rowsCss, old: [], now: [], unknown: true };
  assert.deepEqual(traced({ "packages/ui-kit/src/Rows.module.css": failed }), { names: [], untraced: ["packages/ui-kit/src/Rows.module.css"] }, "git gave no changed lines");
  assert.deepEqual(traced({ "packages/ui-kit/src/Rows.tsx": [1, 4] }).untraced, [], "an import line names its binding, which is traced");
  const module = 'import "./side.css";\nregister(Row);\nexport function Row() {\n  return null;\n}';
  assert.equal(exportsReached(module, [2]), null, "a top-level statement is in no named thing");
  assert.equal(exportsReached(module, [1]), null, "a side-effect import");
  assert.equal(exportsReached(module, [4]), null, "a statement that is not a declaration uses the changed one");
});

test("a light file's screens stay on the targeted list beside a traced deep file", () => {
  const found = traced({ "plugins/uplink/ui/src/pages/move/Move.tsx": [3], "packages/ui-kit/src/Rows.module.css": [6] });
  assert.deepEqual(found.names, ["gm-accounts", "gm-move"]);
});

test("a stylesheet's changed lines name classes and custom properties, or nothing", () => {
  assert.deepEqual(cssNamed(rowsCss, [1, 2]), { classes: new Set(["row"]), properties: new Set() });
  assert.deepEqual(cssNamed(tokens, [2]), { classes: new Set(), properties: new Set(["--space-2"]) });
  assert.equal(cssNamed(tokens, [1]), null, "the :root selector itself");
  assert.equal(cssNamed("@media (width < 600px) {\n  .a {\n    gap: 0;\n  }\n}", [1]), null, "an @media line");
  assert.deepEqual(cssNamed("@media (width < 600px) {\n  .a {\n    gap: 0;\n  }\n}", [3]).classes, new Set(["a"]));
  assert.equal(cssNamed("@keyframes spin {\n  to {\n    rotate: 1turn;\n  }\n}", [3]), null, "a keyframe");
  assert.deepEqual(cssNamed('.a {\n  /* a note; with a brace { */\n  content: "}";\n}', [2, 3]).classes, new Set(["a"]), "comments and strings hold no structure");
});

test("a selector's classes leave out :global(...) and attribute values", () => {
  assert.deepEqual(selectorClasses(".trigger :is(svg, :global(.i))"), ["trigger"]);
  assert.deepEqual(selectorClasses(':global(:root[data-title-bar="own"]) .toggle'), ["toggle"]);
  assert.deepEqual(selectorClasses('a[href$=".css"]'), []);
});

test("a diff's hunks give the changed lines on each side", () => {
  assert.deepEqual(diffLines("@@ -3,2 +3 @@\n-a\n-b\n+c\n@@ -10,0 +11,2 @@\n+d\n+e"), { old: [3, 4], now: [3, 11, 12] });
});
