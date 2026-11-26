import assert from "node:assert/strict";
import test from "node:test";

import { cssGlyphs, docGlyphs, glyphsIn, iconClass, kebab, keptGlyphs, mapGlyphs, problems, staleLine } from "./icon-set.mjs";

const TSX = `const ICONS = {
  archive: Archive,
  backup: DatabaseBackup,
  company: Building2,
} satisfies Record<string, LucideIcon>;`;

const MD = `## The set

| Concept | Lucide | Means | Color |
| --- | --- | --- | --- |
| \`archive\` | \`archive\` | An archive | its text |
| \`backup\` | \`database-backup\` | A backup | its text |
| \`company\` | \`building-2\` | A company | its text |

## Kept for later

Glyphs kept: \`lock\`, \`power\`.

## Adding an icon
`;

test("a Lucide name becomes its file's name", () => {
  assert.equal(kebab("BookCheck"), "book-check");
  assert.equal(kebab("Building2"), "building-2");
  assert.equal(kebab("Trash2"), "trash-2");
});

test("the map, the doc, and the kept glyphs are read", () => {
  assert.deepEqual(mapGlyphs(TSX), { archive: "archive", backup: "database-backup", company: "building-2" });
  assert.deepEqual(docGlyphs(MD), mapGlyphs(TSX));
  assert.deepEqual(keptGlyphs(MD), ["lock", "power"]);
  assert.deepEqual(cssGlyphs(mapGlyphs(TSX), keptGlyphs(MD)), ["archive", "building-2", "database-backup", "lock", "power"]);
});

test("a set that agrees has no problems", () => {
  const map = mapGlyphs(TSX);
  assert.deepEqual(problems({ map, doc: docGlyphs(MD), frameGlyphs: { archive: "a.html" }, lucideImports: [] }), []);
});

// D-DS-158: each way the set can drift fails, one line each.
test("each drift is named", () => {
  const map = { ...mapGlyphs(TSX), takeout: "archive", extra: "star" };
  const doc = { ...docGlyphs(MD), gone: "lock" };
  const found = problems({ map, doc, frameGlyphs: { lightbulb: "x.html" }, lucideImports: ["page.tsx"] });
  assert.ok(found.some((line) => line.startsWith("takeout (archive) is in the ui-kit's map but not in")));
  assert.ok(found.some((line) => line.startsWith("gone is in docs/design/icons.md but not in the ui-kit's map")));
  assert.ok(found.some((line) => line === "archive stands for archive, takeout: one concept, one icon"));
  assert.ok(found.some((line) => line === "x.html draws lightbulb, which no concept names"));
  assert.ok(found.some((line) => line.startsWith("page.tsx imports lucide-react")));
});

// TEST-063: the likeliest drift, a glyph changed in the map but not in the doc.
test("a concept whose glyph differs between the map and the doc is named", () => {
  const map = { ...mapGlyphs(TSX), backup: "archive-restore" };
  const found = problems({ map, doc: docGlyphs(MD), frameGlyphs: {}, lucideImports: [] });
  assert.deepEqual(found, ["backup draws archive-restore in the map but database-backup in docs/design/icons.md"]);
});

// TEST-063: a stale icons.css is one line, and a current one none.
test("a stale icons.css is named", () => {
  assert.equal(staleLine(true), null);
  assert.match(staleLine(false), /^icons\.css is not what icons\.mjs writes now/);
});

// MOD-330: every tool writes one shape, and the scan reads either order.
test("a frame icon is found in any class order", () => {
  assert.equal(iconClass("mail", "md", "fo-Icon-done"), "i i-mail md fo-Icon-done");
  assert.deepEqual(glyphsIn('<span class="i md i-archive"></span><span class="i i-mail"></span><b class="i-not-an-icon"></b>'), ["archive", "mail"]);
});
