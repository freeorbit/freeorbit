#!/usr/bin/env node
// Holds the locked icon set (D-DS-154 to D-DS-158, D-DS-160). The set is the
// ui-kit's map in Icon.tsx, written out in docs/design/icons.md; icons.css is
// built from the map and the doc's kept-for-later glyphs. It fails when:
//
// - a concept or glyph is in the map and not the doc, or the other way;
// - two concepts share a glyph;
// - a frame draws a glyph no concept names;
// - a file imports lucide-react itself, outside Icon.tsx;
// - icons.css is not what icons.mjs writes now.
//
//     node tools/design/icon-set.mjs
//
// It goes if it never fails in ten chunks, or only blocks icons the designer
// would approve anyway (D-DS-160).

import { readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

export const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
export const ICON_TSX = "packages/ui-kit/src/content/Icon/Icon.tsx";
export const ICONS_MD = "docs/design/icons.md";

/** A Lucide component's file name: BookCheck is book-check, Building2 is building-2. */
export function kebab(component) {
  return component
    .replace(/([a-z0-9])([A-Z])/g, "$1-$2")
    .replace(/([a-zA-Z])(\d)/g, "$1-$2")
    .toLowerCase();
}

/** The ui-kit's map, concept to glyph, from Icon.tsx's text. */
export function mapGlyphs(iconTsx) {
  const start = iconTsx.indexOf("const ICONS = {");
  const end = iconTsx.indexOf("} satisfies", start);
  if (start < 0 || end < 0) throw new Error(`No ICONS map in ${ICON_TSX}`);
  const map = {};
  for (const [, concept, component] of iconTsx.slice(start, end).matchAll(/^\s*(\w+): (\w+),$/gm)) {
    map[concept] = kebab(component);
  }
  return map;
}

/** The doc's set, concept to glyph: every table row of the form | `concept` | `glyph` |. */
export function docGlyphs(iconsMd) {
  const doc = {};
  for (const [, concept, glyph] of iconsMd.matchAll(/^\| `(\w+)` \| `([a-z0-9-]+)` \|/gm)) {
    doc[concept] = glyph;
  }
  return doc;
}

/** The glyphs kept for later, assigned to no concept (D-DS-157): the backticked names under "## Kept for later". */
export function keptGlyphs(iconsMd) {
  const at = iconsMd.indexOf("## Kept for later");
  if (at < 0) return [];
  const next = iconsMd.indexOf("\n## ", at + 1);
  const part = iconsMd.slice(at, next < 0 ? undefined : next);
  return [...part.matchAll(/`([a-z0-9-]+)`/g)].map((m) => m[1]);
}

/** The icon names the frames can draw, from icons.css. One reader for every tool (MOD-330). */
export function knownIcons(css) {
  return [...css.matchAll(/^\.i-([a-z0-9-]+) \{/gm)].map((m) => m[1]);
}

/** One frame icon's class: `i i-<name>`, then its size and tone. The one shape every tool writes (MOD-330). */
export function iconClass(name, size = "", tone = "") {
  return ["i", `i-${name}`, size, tone].filter(Boolean).join(" ");
}

/** The glyphs one frame's HTML draws: each `i-<name>` in a class that also holds `i`, in any order. */
export function glyphsIn(html) {
  const found = [];
  for (const [, classes] of html.matchAll(/class="([^"]*)"/g)) {
    const tokens = classes.split(/\s+/);
    if (!tokens.includes("i")) continue;
    for (const token of tokens) if (/^i-[a-z0-9-]+$/.test(token)) found.push(token.slice(2));
  }
  return found;
}

/** The line to print when icons.css is stale, from whether icons.mjs --check passed. */
export function staleLine(cssIsCurrent) {
  return cssIsCurrent ? null : "icons.css is not what icons.mjs writes now: run node tools/design/icons.mjs";
}

/** Every glyph icons.css holds: the map's, then the kept ones, each once, in order. */
export function cssGlyphs(map, kept) {
  return [...new Set([...Object.values(map).sort(), ...kept])];
}

/** What is wrong with the set. Each problem is one line. */
export function problems({ map, doc, frameGlyphs, lucideImports }) {
  const out = [];
  for (const [concept, glyph] of Object.entries(map)) {
    if (!(concept in doc)) out.push(`${concept} (${glyph}) is in the ui-kit's map but not in ${ICONS_MD}`);
    else if (doc[concept] !== glyph) out.push(`${concept} draws ${glyph} in the map but ${doc[concept]} in ${ICONS_MD}`);
  }
  for (const concept of Object.keys(doc)) {
    if (!(concept in map)) out.push(`${concept} is in ${ICONS_MD} but not in the ui-kit's map`);
  }
  const byGlyph = {};
  for (const [concept, glyph] of Object.entries(map)) (byGlyph[glyph] ??= []).push(concept);
  for (const [glyph, concepts] of Object.entries(byGlyph)) {
    if (concepts.length > 1) out.push(`${glyph} stands for ${concepts.join(", ")}: one concept, one icon`);
  }
  const known = new Set(Object.values(map));
  for (const [glyph, where] of Object.entries(frameGlyphs)) {
    if (!known.has(glyph)) out.push(`${where} draws ${glyph}, which no concept names`);
  }
  for (const file of lucideImports) out.push(`${file} imports lucide-react; name a concept with <Icon> instead`);
  return out;
}

export const HOW_TO_PROPOSE = `To add an icon, propose it to the designer: the concept, its Lucide glyph, what it means, and its color, with a picture. On a yes, log the decision, add its row to ${ICONS_MD}, and add it to the ui-kit's map in ${ICON_TSX}; then run node tools/design/icons.mjs (D-DS-158).`;

function files(pattern) {
  return execFileSync("git", ["ls-files", "--cached", "--others", "--exclude-standard", "--", pattern], { cwd: ROOT, encoding: "utf8" })
    .split("\n")
    .filter(Boolean);
}

/** The first frame that draws each glyph. */
function frameGlyphsOf() {
  const found = {};
  for (const file of files("docs/design/frames/**/*.html")) {
    if (file.includes("/shared/")) continue;
    for (const glyph of glyphsIn(readFileSync(join(ROOT, file), "utf8"))) found[glyph] ??= file;
  }
  return found;
}

function lucideImportsOf() {
  return [...files("apps/**/*.ts*"), ...files("packages/**/*.ts*"), ...files("plugins/**/*.ts*")]
    .filter((file) => file !== ICON_TSX && !file.includes("node_modules"))
    .filter((file) => /from "lucide-react"/.test(readFileSync(join(ROOT, file), "utf8")));
}

if (process.argv[1] && relative(process.argv[1], fileURLToPath(import.meta.url)) === "") {
  const map = mapGlyphs(readFileSync(join(ROOT, ICON_TSX), "utf8"));
  const doc = docGlyphs(readFileSync(join(ROOT, ICONS_MD), "utf8"));
  const found = problems({ map, doc, frameGlyphs: frameGlyphsOf(), lucideImports: lucideImportsOf() });
  let current = true;
  try {
    execFileSync(process.execPath, [join(ROOT, "tools/design/icons.mjs"), "--check"], { cwd: ROOT, stdio: "pipe" });
  } catch {
    current = false;
  }
  const stale = staleLine(current);
  if (stale) found.push(stale);
  if (found.length === 0) {
    console.log(`The icon set holds: ${Object.keys(map).length} concepts, each its own icon.`);
  } else {
    for (const line of found) console.log(line);
    if (!stale || found.length > 1) console.log(`\n${HOW_TO_PROPOSE}`);
    process.exit(1);
  }
}
