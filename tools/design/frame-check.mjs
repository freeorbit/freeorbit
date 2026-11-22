#!/usr/bin/env node
// Checks that each design frame draws only from the shared styles (D-DS-091,
// D-DS-094, docs/design/frames.md):
//
//   - a class is in kit.css, pages.css, frame.css, or icons.css, or the frame's
//     own style block defines it;
//   - an inline style sets layout only, never a look value such as a color;
//   - a frame's own style block sets layout only too. Every block's look
//     values were moved onto the pages' own styles in chunk 39a5 (D-DS-098).
//
//     pnpm design:frames

import { readFileSync, readdirSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(import.meta.dirname, "../..");
const FRAMES = join(ROOT, "docs/design/frames");
const SHARED = join(FRAMES, "shared");

/** A property that says where a thing sits or how big it is, not how it looks. */
const LAYOUT =
  /^(width|height|min-width|max-width|min-height|max-height|flex(-[a-z]+)?|display|grid(-[a-z-]+)?|align-[a-z]+|justify-[a-z]+|place-[a-z]+|order|position|top|left|right|bottom|inset|overflow(-[xy])?|white-space|text-align|vertical-align|margin(-[a-z]+)?|padding(-[a-z]+)?|gap|row-gap|column-gap|z-index|visibility|box-sizing|overflow-wrap|word-break|text-overflow|transform|resize|table-layout|border-collapse|list-style|content)$/;

/** Every class name a stylesheet's selectors use. */
export function classesIn(css) {
  const bare = css.replace(/\/\*[\s\S]*?\*\/|url\([^)]*\)|"[^"]*"/g, "");
  return new Set([...bare.matchAll(/\.([A-Za-z_][\w-]*)/g)].map((m) => m[1]));
}

/** The properties in a list of declarations that are look values. A custom property is data, not a look. */
export function lookProps(declarations) {
  return [...declarations.matchAll(/(^|[;{\s])(--)?([a-z-]+)\s*:/g)]
    .filter((m) => !m[2] && !LAYOUT.test(m[3]))
    .map((m) => m[3]);
}

/**
 * What one frame's HTML breaks: each class nothing defines, each inline look
 * value, and how many look values its own style blocks hold.
 */
export function readFrame(html, known) {
  const blocks = [...html.matchAll(/<style>([\s\S]*?)<\/style>/g)].map((m) => m[1]);
  const own = new Set(blocks.flatMap((block) => [...classesIn(block)]));
  const unknown = new Set();
  for (const match of html.matchAll(/\bclass="([^"]*)"/g)) {
    for (const name of match[1].split(/\s+/).filter(Boolean)) if (!known.has(name) && !own.has(name)) unknown.add(name);
  }
  const inline = [...html.matchAll(/\bstyle="([^"]*)"/g)].flatMap((m) => lookProps(m[1]).map((prop) => `${prop} in style="${m[1]}"`));
  const counted = blocks.reduce((sum, block) => sum + lookProps(block.replace(/[^{}]*\{/g, "{")).length, 0);
  return { unknown: [...unknown], inline, counted };
}

function frameFiles(dir) {
  const out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) {
      if (path !== SHARED) out.push(...frameFiles(path));
    } else if (entry.name.endsWith(".html")) out.push(path);
  }
  return out.sort();
}

function knownClasses() {
  const read = (name) => readFileSync(join(SHARED, name), "utf8");
  return new Set(["kit.css", "pages.css", "frame.css", "icons.css"].flatMap((name) => [...classesIn(read(name))]));
}

function main() {
  const known = knownClasses();
  const problems = [];
  for (const path of frameFiles(FRAMES)) {
    const file = relative(ROOT, path);
    const { unknown, inline, counted } = readFrame(readFileSync(path, "utf8"), known);
    for (const cls of unknown) problems.push(`${file}: class "${cls}" is in no shared stylesheet`);
    for (const found of inline) problems.push(`${file}: an inline style sets a look value: ${found}`);
    if (counted > 0) problems.push(`${file}: its style block sets ${counted} look values. A frame's style block holds layout only; use the page's own class.`);
  }
  if (problems.length > 0) {
    console.error(problems.join("\n"));
    console.error(`${problems.length} to fix in the frames.`);
    process.exit(1);
  }
  console.log("Every frame draws from the shared styles.");
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
