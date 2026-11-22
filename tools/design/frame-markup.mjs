#!/usr/bin/env node
// The stale-frame check (D-DS-119): a frame writes each piece with the markup
// the gallery's real component draws, so a piece whose markup changes cannot
// leave frames behind. It fails
//
//   - a piece's class on another element, or outside the part it sits in;
//   - a piece's class the gallery never draws;
//   - a piece's class without the classes the piece always writes beside it,
//     as GuideTabs' Add a task without Button's (39a6);
//   - a control with no class where the piece draws one with a class, as a
//     bare button in GuideTabs' row (39a4). A tag the gallery only draws
//     with a class, such as a table, fails bare anywhere, as Reply's did.
//
// It reads frames/shared/pieces.html, so run pnpm design:pieces after a piece
// changes. A piece the gallery does not hold, such as the shell's sidebar
// (gap 31), is not checked.
//
//     pnpm design:stale

import { readFileSync, readdirSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(import.meta.dirname, "../..");
const FRAMES = join(ROOT, "docs/design/frames");

const VOID = new Set(["input", "br", "img", "hr", "meta", "link", "col", "area", "source", "wbr"]);
/** A page's own class (D-DS-097): a control with one is the page's, not stale markup. */
const PAGE_CLASS = /^(gm|dr|app)-/;
const CONTROLS = new Set(["button", "input", "textarea", "select", "table"]);

/** The piece a class belongs to, such as `Button` for `fo-Button-primary`. */
const pieceOf = (cls) => cls.split("-")[1];

/**
 * Each element of a page that matters here: its tag, its piece classes, and
 * the piece classes it sits in, nearest first. A script, a style, a comment,
 * and the HTML the gallery offers to copy are no markup.
 */
export function elements(html) {
  const body = html.replace(/<(script|style|details)\b[\s\S]*?<\/\1>|<!--[\s\S]*?-->/g, "");
  const out = [];
  const open = [];
  for (const match of body.matchAll(/<(\/?)([a-z][a-z0-9]*)([^>]*)>/gi)) {
    const [, closing, name, attrs] = match;
    const tag = name.toLowerCase();
    if (closing) {
      while (open.length > 0) if (open.pop().tag === tag) break;
      continue;
    }
    const all = (attrs.match(/\bclass="([^"]*)"/)?.[1] ?? "").split(/\s+/).filter(Boolean);
    const classes = all.filter((cls) => cls.startsWith("fo-"));
    const element = { tag, classed: classes.length > 0 || all.some((cls) => PAGE_CLASS.test(cls)), classes, around: open.filter((each) => each.classes.length > 0).reverse() };
    out.push(element);
    if (!VOID.has(tag) && !attrs.trimEnd().endsWith("/")) open.push(element);
  }
  return out;
}

/** The class of the same piece an element sits in, nearest first, or "" for none. */
function container(element, piece) {
  for (const outer of element.around) {
    const found = outer.classes.find((cls) => pieceOf(cls) === piece);
    if (found) return found;
  }
  return "";
}

const add = (map, key, value) => map.set(key, (map.get(key) ?? new Set()).add(value));

/**
 * What the gallery draws. For each class its elements and the parts of its
 * piece it sits in, and for each control it draws inside a piece, whether
 * that control has a class.
 */
export function galleryMarkup(html) {
  const tags = new Map();
  const inside = new Map();
  const pieces = new Set();
  const classedControls = new Set();
  const bareControls = new Set();
  const beside = new Map();
  const classedTags = new Set();
  const bareTags = new Set();
  for (const element of elements(html)) {
    for (const cls of element.classes) {
      pieces.add(pieceOf(cls));
      add(tags, cls, element.tag);
      add(inside, cls, container(element, pieceOf(cls)));
      const others = element.classes.filter((each) => each !== cls);
      beside.set(cls, beside.has(cls) ? beside.get(cls).filter((each) => others.includes(each)) : others);
    }
    if (!CONTROLS.has(element.tag)) continue;
    (element.classed ? classedTags : bareTags).add(element.tag);
    // Any piece around it counts: a Reply's table sits in a Table inside the Reply.
    for (const cls of element.around.flatMap((outer) => outer.classes)) (element.classed ? classedControls : bareControls).add(`${cls} ${element.tag}`);
  }
  return { tags, inside, pieces, beside, classedControls, bareControls, classedTags, bareTags };
}

/** What one frame's markup breaks, each as one line. */
export function staleMarkup(html, gallery) {
  const found = new Set();
  for (const element of elements(html)) {
    for (const cls of element.classes) {
      const piece = pieceOf(cls);
      if (!gallery.pieces.has(piece)) continue;
      const tags = gallery.tags.get(cls);
      if (!tags) {
        found.add(`${cls} is drawn nowhere on the gallery`);
        continue;
      }
      if (!tags.has(element.tag)) found.add(`${cls} is on a <${element.tag}>, and the piece draws it on ${[...tags].map((tag) => `<${tag}>`).join(" or ")}`);
      for (const needed of gallery.beside.get(cls)) if (!element.classes.includes(needed)) found.add(`${cls} is written without ${needed}, which the piece always writes beside it`);
      // A class the piece draws at its top may sit inside anything.
      const places = gallery.inside.get(cls);
      if (!places.has("") && !places.has(container(element, piece))) found.add(`${cls} sits outside ${[...places].join(" or ")}`);
    }
    if (element.classed || !CONTROLS.has(element.tag)) continue;
    if (gallery.classedTags.has(element.tag) && !gallery.bareTags.has(element.tag)) {
      found.add(`a bare <${element.tag}>, and the gallery only draws one with a piece's class`);
      continue;
    }
    for (const cls of element.around[0]?.classes ?? []) {
      const key = `${cls} ${element.tag}`;
      if (gallery.classedControls.has(key) && !gallery.bareControls.has(key)) found.add(`a bare <${element.tag}> in ${cls}, where the piece draws one with a class`);
    }
  }
  return [...found];
}

/** Every frame but the generated ones: the shared pages and the gallery's screens. */
function frameFiles(dir = FRAMES) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return entry.name === "shared" || relative(FRAMES, path) === join("app", "gallery") ? [] : frameFiles(path);
    return entry.name.endsWith(".html") ? [path] : [];
  });
}

function main() {
  const gallery = galleryMarkup(readFileSync(join(FRAMES, "shared/pieces.html"), "utf8"));
  const problems = frameFiles()
    .sort()
    .flatMap((path) => staleMarkup(readFileSync(path, "utf8"), gallery).map((line) => `${relative(ROOT, path)}: ${line}`));
  if (problems.length > 0) {
    console.error(problems.join("\n"));
    console.error(`${problems.length} to fix: copy the piece's HTML from docs/design/frames/shared/pieces.html.`);
    process.exit(1);
  }
  console.log("Every frame writes each piece as the gallery draws it.");
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
