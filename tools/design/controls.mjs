#!/usr/bin/env node
// CS-SHARE: each screen uses the ui-kit's pieces, and each one looks the same
// everywhere (D-DS-136). Two checks, run in `pnpm check`:
//
//   code    a screen that draws its own control: a raw element a piece covers,
//           such as <button> or <table>, an element made clickable, or a style
//           that frames a control or a field. And a page that draws its own
//           box: a corner with a border or a fill. The shell's own boxes wait
//           for chunk 36 (gap 31)
//   frames  the same control, by its words, drawn with different icons in
//           two frames, such as "Next:" with a chevron in one and not another
//
//   node tools/design/controls.mjs [code | frames]    both when none is named
//
// A deliberate control goes in controls-allow.json with its reason. The boxes
// there are the ones pages drew when the check began: one that has gone leaves
// the list, and a new one needs a decision. The checks report facts; a person
// decides whether a hit is drift.

import { readFileSync, readdirSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { designPaths, frameFiles } from "freeorbit-workflow/features/design/lib/frames.mjs";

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

/** The piece to use in place of each raw element. */
const PIECE_FOR = {
  a: "TextLink",
  button: "Button, or the piece that holds one, such as SelectableRow or PageTabs",
  dialog: "ConfirmDialog",
  input: "TextField, TextArea, DateField, Checkbox, Radio, or Select",
  progress: "Progress",
  select: "Select",
  table: "Table",
  textarea: "TextArea",
};

/** A start tag's attributes: up to the first `>` that is in no braces, so an arrow function does not end it. */
function attributes(tsx, from) {
  let depth = 0;
  for (let at = from; at < tsx.length; at++) {
    if (tsx[at] === "{") depth++;
    else if (tsx[at] === "}") depth--;
    else if (tsx[at] === ">" && depth === 0) return tsx.slice(from, at);
  }
  return tsx.slice(from);
}

/**
 * The controls a TSX file draws by hand: a raw element a piece covers, or
 * another element made clickable. Each has its tag, line, and first style
 * class, by which it is allowed.
 */
export function rawControls(tsx) {
  const found = [];
  for (const match of tsx.matchAll(/<([a-z][a-z0-9]*)(?=[\s/>])/g)) {
    const tag = match[1];
    const given = attributes(tsx, match.index + match[0].length);
    const clickable = !(tag in PIECE_FOR) && /(^|\s)onClick=/.test(given);
    if (!(tag in PIECE_FOR) && !clickable) continue;
    const name = given.match(/className=\{[\s\S]*?styles\.([A-Za-z0-9_]+)/)?.[1] ?? null;
    found.push({ tag, line: tsx.slice(0, match.index).split("\n").length, name, clickable });
  }
  return found;
}

/**
 * The boxes a page style draws: a rule with a corner and a border or a fill,
 * as a panel, an inset, or framed rows have. A corner alone, a line between
 * rows, and colored words are not boxes. Selectors that share a rule are a
 * box each, so taking one out of the rule adds no box.
 */
export function ownBoxes(css) {
  const hits = cssRules(css).filter(({ body }) => {
    const rounded = /(^|[\s;])border-radius:\s*(?!0\b|inherit)[^\s;]/.test(body);
    const framed = /(^|[\s;])border:\s*(?!0\b|none)[^\s;]/.test(body);
    const filled = /(^|[\s;])background(-color)?:\s*(?!none|transparent|inherit)[^\s;]/.test(body);
    return rounded && (framed || filled);
  });
  return [...new Set(hits.flatMap((rule) => rule.selector.split(/,(?![^(]*\))/).map((selector) => selector.trim())))];
}

/**
 * The code check: each page style that draws its own control, and each
 * control drawn by hand, less the allowed ones. `used` gains the allowed keys.
 */
export function checkCode(root = ROOT, allow = ALLOW.code, used = new Set()) {
  const problems = [];
  const allowed = (key) => {
    if (!allow[key]) return false;
    used.add(key);
    return true;
  };
  for (const folder of sourceFolders(root)) {
    const tsx = walk(folder, [".tsx"]);
    for (const path of tsx) {
      const file = relative(root, path);
      for (const { tag, line, name, clickable } of rawControls(readFileSync(path, "utf8"))) {
        if (allowed(`${file} <${tag}>${name ? ` .${name}` : ""}`)) continue;
        problems.push(
          clickable
            ? `${file}:${line}: a <${tag}> made clickable. Use Button, or the piece that holds one (CS-SHARE).`
            : `${file}:${line}: a raw <${tag}>. Use ${PIECE_FOR[tag]} (CS-SHARE).`,
        );
      }
    }
    for (const cssPath of walk(folder, [".module.css"])) {
      const base = cssPath.split("/").pop();
      const users = tsx.filter((path) => readFileSync(path, "utf8").includes(base));
      const fields = new Set(users.flatMap((path) => [...fieldClasses(readFileSync(path, "utf8"))]));
      const file = relative(root, cssPath);
      for (const hit of ownControls(readFileSync(cssPath, "utf8"), fields)) {
        if (allowed(`${file} ${hit.selector}`)) continue;
        problems.push(`${file}: ${hit.selector} draws its own ${hit.kind}. Use the ui-kit piece (CS-SHARE).`);
      }
    }
  }
  return problems;
}

/** Where pages are: the shell draws its own boxes until chunk 36, and the gallery only lays pieces out. */
const NOT_A_PAGE = /^apps\/desktop\/src\/(shell|gallery)\//;

/**
 * The box check: each box a page draws that is not on the list, and each
 * listed one that has gone, so the list can only get shorter.
 */
export function checkBoxes(root = ROOT, allow = ALLOW.boxes) {
  const problems = [];
  const left = new Map(Object.entries(allow).map(([file, selectors]) => [file, new Set(selectors)]));
  for (const folder of sourceFolders(root)) {
    for (const path of walk(folder, [".module.css"])) {
      const file = relative(root, path);
      if (NOT_A_PAGE.test(file)) continue;
      for (const selector of ownBoxes(readFileSync(path, "utf8"))) {
        if (left.get(file)?.delete(selector)) continue;
        problems.push(`${file}: ${selector} draws its own box. Use Panel, Inset, Rows, GroupBox, or the piece it stands for (CS-SHARE, D-DS-136).`);
      }
    }
  }
  for (const [file, selectors] of left) {
    for (const selector of selectors) problems.push(`${file}: ${selector} draws no box now. Take it off \`boxes\` in tools/design/controls-allow.json.`);
  }
  return problems;
}

/** The code checks together, with each allowed control that is no longer drawn. */
export function checkScreens(root = ROOT, allow = ALLOW) {
  const used = new Set();
  const controls = checkCode(root, allow.code, used);
  const gone = Object.keys(allow.code)
    .filter((key) => !used.has(key))
    .map((key) => `${key}: allowed and no longer drawn. Take it off \`code\` in tools/design/controls-allow.json.`);
  return [...controls, ...gone, ...checkBoxes(root, allow.boxes)];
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
    ...(which === "frames" ? [] : checkScreens()),
    ...(which === "code" ? [] : checkFrames()),
  ];
  for (const problem of problems) console.log(problem);
  console.log(problems.length === 0 ? "Each screen uses the pieces, and each control is drawn one way." : `${problems.length} to fix with a ui-kit piece. An exception goes in tools/design/controls-allow.json: a control with its reason, a box with a decision.`);
  process.exit(problems.length === 0 ? 0 : 1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
