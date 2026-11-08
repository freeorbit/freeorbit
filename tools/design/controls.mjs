#!/usr/bin/env node
// CS-SHARE: shared controls live in the ui-kit, and each one looks the same
// everywhere. Two checks, run in `pnpm check`:
//
//   code    a style in the app or a plugin that draws its own framed control
//           (a frame, a corner, and a pointer), or frames a text field, and
//           a page that draws a raw <input>, <textarea>, or <select>
//   frames  the same control, by its words, drawn with different icons in
//           two frames, such as "Next:" with a chevron in one and not another
//
//   node tools/design/controls.mjs [code | frames]    both when none is named
//
// A deliberate exception goes in controls-allow.json with its reason. The
// checks report facts; a person decides whether a hit is drift.

import { readFileSync, readdirSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { designPaths, frameFiles } from "freeorbit-workflow/lib/design/frames.mjs";

const ROOT = resolve(import.meta.dirname, "../..");
const ALLOW = JSON.parse(readFileSync(join(import.meta.dirname, "controls-allow.json"), "utf8"));

/** Every file under a folder whose name ends with one of the endings. */
function walk(dir, endings) {
  const out = [];
  let entries;
  try {
    entries = readdirSync(dir, { withFileTypes: true });
  } catch {
    return out;
  }
  for (const entry of entries) {
    if (entry.name === "node_modules" || entry.name.startsWith(".")) continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...walk(path, endings));
    else if (endings.some((end) => entry.name.endsWith(end))) out.push(path);
  }
  return out;
}

/** The app's and every plugin's source folders: the ui-kit is where controls belong, so it is not one of them. */
export function sourceFolders(root = ROOT) {
  const plugins = readdirSync(join(root, "plugins"), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => join(root, "plugins", entry.name, "ui/src"));
  return [join(root, "apps/desktop/src"), ...plugins];
}

/** Each CSS rule as its selector and body, comments dropped. Nested at-rules keep their inner rules. */
export function cssRules(text) {
  const clean = text.replace(/\/\*[\s\S]*?\*\//g, "");
  return [...clean.matchAll(/([^{}@;]+)\{([^{}]*)\}/g)].map((match) => ({
    selector: match[1].trim().replace(/\s+/g, " "),
    body: match[2],
  }));
}

/** The class names a TSX file puts on a text field: `<input` or `<textarea` with `className={styles.x}`. */
export function fieldClasses(tsx) {
  const found = new Set();
  for (const match of tsx.matchAll(/<(input|textarea)\b[^>]*?className=\{styles\.([A-Za-z0-9_]+)\}/g)) found.add(match[2]);
  return found;
}

/** The first class in a selector, such as `next` for `.next:hover`. */
function firstClass(selector) {
  return selector.match(/\.([A-Za-z0-9_-]+)/)?.[1] ?? null;
}

/**
 * The rules in one style file that draw a control the ui-kit owns. A framed
 * control has a one-pixel frame, a corner, and a pointer; a field is a class
 * some TSX file puts on an input and that draws a frame.
 */
export function ownControls(css, fields) {
  const hits = [];
  for (const rule of cssRules(css)) {
    // A frame is a 1px border, written raw or as the look's border-width token (MOD-097).
    const framed = /(^|\s|;)border:\s*(1px|var\(--border-width\))/.test(rule.body) && /border-radius/.test(rule.body);
    if (!framed) continue;
    const name = firstClass(rule.selector);
    if (/cursor:\s*pointer/.test(rule.body)) hits.push({ selector: rule.selector, kind: "framed control" });
    else if (name && fields.has(name)) hits.push({ selector: rule.selector, kind: "text field" });
  }
  // A button drawn as words: no frame, no fill, and a pointer, as Button's text and plain variants are (MOD-098).
  for (const rule of cssRules(css)) {
    const frameless = /(^|\s|;)border:\s*(0|none)\b/.test(rule.body);
    const unfilled = /background:\s*(none|transparent)\b/.test(rule.body);
    if (frameless && unfilled && /cursor:\s*pointer/.test(rule.body)) hits.push({ selector: rule.selector, kind: "text button" });
  }
  return hits;
}

/** The raw form controls a TSX file draws, each as its tag and line, such as `input:12`. */
export function rawControls(tsx) {
  const found = [];
  for (const match of tsx.matchAll(/<(input|textarea|select)\b/g)) {
    found.push(`${match[1]}:${tsx.slice(0, match.index).split("\n").length}`);
  }
  return found;
}

/** The code check: each page style that draws its own control, and each raw form control, less the allowed ones. */
export function checkCode(root = ROOT, allow = ALLOW.code) {
  const problems = [];
  for (const folder of sourceFolders(root)) {
    const tsx = walk(folder, [".tsx"]);
    for (const path of tsx) {
      const file = relative(root, path);
      for (const at of rawControls(readFileSync(path, "utf8"))) {
        const [tag] = at.split(":");
        if (allow[`${file} <${tag}>`]) continue;
        problems.push(`${file}:${at.split(":")[1]}: a raw <${tag}>. Use TextField, TextArea, DateField, Checkbox, Radio, or Select (CS-SHARE).`);
      }
    }
    for (const cssPath of walk(folder, [".module.css"])) {
      const base = cssPath.split("/").pop();
      const users = tsx.filter((path) => readFileSync(path, "utf8").includes(base));
      const fields = new Set(users.flatMap((path) => [...fieldClasses(readFileSync(path, "utf8"))]));
      const file = relative(root, cssPath);
      for (const hit of ownControls(readFileSync(cssPath, "utf8"), fields)) {
        if (allow[`${file} ${hit.selector}`]) continue;
        problems.push(`${file}: ${hit.selector} draws its own ${hit.kind}. Use the ui-kit piece (CS-SHARE).`);
      }
    }
  }
  return problems;
}

const VOID = new Set(["br", "img", "input", "meta", "link", "hr", "source", "col", "area", "wbr"]);

/**
 * The controls in a frame: each element with `btn` or `accent-text` in its
 * class, its words, and the icons it draws, from `i-*` children and the `out`
 * and `caret` classes, which add one after the words.
 */
export function frameControls(html) {
  const body = html.replace(/<script[\s\S]*?<\/script>/g, "").replace(/<!--[\s\S]*?-->/g, "");
  const controls = [];
  const stack = [];
  const tag = /<(\/?)([a-zA-Z0-9]+)([^>]*)>|([^<]+)/g;
  for (const match of body.matchAll(tag)) {
    const [, closing, name, attrs, text] = match;
    if (text !== undefined) {
      for (const open of stack) if (open.control) open.control.text += text;
      continue;
    }
    const lower = name.toLowerCase();
    if (closing) {
      while (stack.length > 0) {
        const open = stack.pop();
        if (open.control && !stack.some((each) => each.control === open.control)) controls.push(open.control);
        if (open.name === lower) break;
      }
      continue;
    }
    const classes = (attrs.match(/class="([^"]*)"/)?.[1] ?? "").split(/\s+/).filter(Boolean);
    const icons = classes.filter((each) => each.startsWith("i-"));
    if (classes.includes("out")) icons.push("i-external-link");
    if (classes.includes("caret")) icons.push("i-chevron-down");
    const inside = stack.findLast((each) => each.control)?.control;
    if (inside) inside.icons.push(...icons);
    const isControl = !inside && (classes.includes("btn") || classes.includes("accent-text"));
    const entry = { name: lower, control: isControl ? { text: "", icons } : inside ?? null };
    if (!VOID.has(lower) && !attrs.trim().endsWith("/")) stack.push(entry);
    else if (isControl) controls.push(entry.control);
  }
  return controls
    .map((control) => ({ key: controlKey(control.text), icons: [...new Set(control.icons)].sort().join(" ") }))
    .filter((control) => control.key);
}

/** A control's words as one key: what comes before a colon, and numbers as #, so "Next: Wise" and "Next: Chase" match. */
export function controlKey(text) {
  const words = text.replace(/&amp;/g, "&").replace(/\s+/g, " ").trim();
  const head = words.includes(":") ? `${words.split(":")[0]}:` : words;
  return head.replace(/\d+/g, "#");
}

/** The frames check: each control drawn with different icons across frames, less the allowed ones. */
export function checkFrames(root = ROOT, allow = ALLOW.frames) {
  const seen = new Map();
  for (const { html: path, name: frame } of frameFiles(designPaths(root))) {
    for (const control of frameControls(readFileSync(path, "utf8"))) {
      if (!seen.has(control.key)) seen.set(control.key, new Map());
      const looks = seen.get(control.key);
      if (!looks.has(control.icons)) looks.set(control.icons, new Set());
      looks.get(control.icons).add(frame);
    }
  }
  const problems = [];
  for (const [key, looks] of seen) {
    if (looks.size < 2 || allow[key]) continue;
    const ways = [...looks].map(([icons, frames]) => `${icons || "no icon"} in ${[...frames].sort().slice(0, 4).join(", ")}${frames.size > 4 ? ` and ${frames.size - 4} more` : ""}`);
    problems.push(`"${key}" is drawn ${looks.size} ways: ${ways.join("; ")}.`);
  }
  return problems;
}

function main() {
  const which = process.argv[2];
  const problems = [
    ...(which === "frames" ? [] : checkCode()),
    ...(which === "code" ? [] : checkFrames()),
  ];
  for (const problem of problems) console.log(problem);
  console.log(problems.length === 0 ? "Controls are shared and drawn one way." : `${problems.length} to fix, or to allow in tools/design/controls-allow.json with a reason.`);
  process.exit(problems.length === 0 ? 0 : 1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
