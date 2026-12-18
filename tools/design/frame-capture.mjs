#!/usr/bin/env node
// Redraws a frame from the app's own markup: starts the app on the screen's
// Reach, takes the page (and, with --panel, the assistant panel), names each
// class as the frames do (<prefix>-<File>-<class>, D-DS-097), turns Lucide
// icons into the frames' icon spans, and writes it into the frame.
//
//     pnpm design:capture <screen> [--panel] [--dry]
//
// Then render it (`pnpm design:render <screen>`), read it beside the app, and
// trim what a still frame cannot show, such as rows past a list's scroll.
// --dry prints the captured markup and writes nothing.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { designPaths, frameFiles } from "freeorbit-workflow/features/design/lib/frames.mjs";

import { scopedName } from "./kit-css.mjs";

const ROOT = resolve(import.meta.dirname, "../..");
const ICONS = join(ROOT, "docs/design/frames/shared/icons.css");
const SHEETS = ["kit.css", "pages.css"].map((name) => join(ROOT, "docs/design/frames/shared", name));
const PANEL = 'aside[aria-label="Assistant"]';

/** Each screen list in the project: the app's and each plugin's. */
export function screenLists(root = ROOT) {
  const lists = [join(root, "docs/app/design/screens.md")];
  const plugins = join(root, "docs/plugins");
  if (existsSync(plugins)) {
    for (const id of readdirSync(plugins)) lists.push(join(plugins, id, "design/screens.md"));
  }
  return lists.filter((path) => existsSync(path));
}

/** A screen's Reach from its row: the scenario, then the run steps. */
export function parseReach(row) {
  const reach = [...row.matchAll(/`([^`]+)`/g)].map((m) => m[1]).find((cell) => cell.includes("›"));
  if (!reach) throw new Error("The row has no Reach with run steps.");
  const [scenario, ...steps] = reach.split("›").map((part) => part.trim());
  return { scenario, steps };
}

/** The icon names the frames can draw, from icons.css (one reader, MOD-330). */
export { knownIcons } from "./icon-set.mjs";
import { knownIcons } from "./icon-set.mjs";

/**
 * Renames each CSS-module class, `_<local>_<hash>_<line>`, to the frames'
 * name, by the file that owns its hash; a module class with no owner is
 * dropped, and any other class kept.
 */
export function renameClasses(html, owners) {
  return html.replace(/ class="([^"]*)"/g, (_, value) => {
    const names = value
      .split(/\s+/)
      .filter(Boolean)
      .map((name) => {
        const m = name.match(/^_(.+)_([a-z0-9]{5})_\d+$/);
        if (!m) return name;
        return owners[m[2]] ? scopedName(m[1], owners[m[2]]) : null;
      })
      .filter(Boolean);
    return names.length ? ` class="${names.join(" ")}"` : "";
  });
}

/**
 * The frame draws the page in its own `main`, so a page wrapper whose first
 * child is the header, or that repeats the main's class, gives way to its
 * children.
 */
export function unwrapPage(body, mainClasses = []) {
  const m = body.match(/^<div class="([a-z]+-[A-Za-z]+-[A-Za-z]+)">([\s\S]*)<\/div>\s*$/);
  if (m && (m[2].startsWith("<header") || mainClasses.includes(m[1]))) return m[2];
  return body;
}

/** One closing block tag a line, so a frame's diff reads. */
export function breakLines(body) {
  return body.replace(/(<\/(?:div|header|section|nav|ul|ol|li|p|footer|aside|h[1-6]|form|fieldset)>)(?=<)/g, "$1\n");
}

/** Drops each dialog overlay, a `div` whose class ends in `Dialog-overlay`, with all it holds. */
export function dropDialogs(html) {
  let out = html;
  for (;;) {
    const open = out.match(/[ \t]*<div class="[^"]*Dialog-overlay\b[^"]*"[^>]*>/);
    if (!open) return out;
    const start = open.index;
    let depth = 0;
    let end = -1;
    for (const tag of out.slice(start).matchAll(/<(\/?)div\b[^>]*>/g)) {
      depth += tag[1] ? -1 : 1;
      if (depth === 0) {
        end = start + tag.index + tag[0].length;
        break;
      }
    }
    if (end < 0) throw new Error("A dialog after main is not closed.");
    out = out.slice(0, start) + out.slice(end).replace(/^\n+/, "\n");
  }
}

/** Writes the markup into the frame's `main`, or into its assistant panel. */
export function splice(html, body, part = "main") {
  if (part === "main") {
    const open = html.match(/<main(?: class="([^"]*)")?[^>]*>/);
    if (!open) throw new Error("The frame has no main.");
    const start = open.index + open[0].length;
    const end = html.indexOf("</main>", start);
    const inner = breakLines(unwrapPage(body, (open[1] ?? "").split(/\s+/)).trim());
    // The app draws a dialog inside main (D-DS-180); a drawn one left after it would cover it (Q-161).
    const rest = /Dialog-overlay/.test(inner) ? dropDialogs(html.slice(end)) : html.slice(end);
    return `${html.slice(0, start)}\n${inner}\n${rest}`;
  }
  const open = html.match(/<aside class="ai-panel[^"]*"[^>]*>/);
  if (!open) throw new Error("The frame has no assistant panel.");
  const start = open.index + open[0].length;
  let depth = 1;
  let end = -1;
  for (const tag of html.slice(start).matchAll(/<(\/?)aside\b/g)) {
    depth += tag[1] ? -1 : 1;
    if (depth === 0) {
      end = start + tag.index;
      break;
    }
  }
  if (end < 0) throw new Error("The frame's assistant panel is not closed.");
  return `${html.slice(0, start)}\n${breakLines(body.trim())}\n${html.slice(end)}`;
}

/** The data attributes a frame's styles read, such as `data-swatch`, so the
 *  capture keeps them while it drops the app's own. */
export function styledData(css) {
  return [...new Set([...css.matchAll(/\[(data-[a-z0-9-]+)/g)].map((m) => m[1]))].sort();
}

/**
 * Runs in the app's page: takes `root`, keeps form values as attributes,
 * draws each Lucide icon as the frames' span, and drops what a frame does not
 * write. Returns the markup and, for each module hash, the style file holding
 * most of its classes (a `composes` copies a few into other files).
 */
export function pageScript(root, icons, styled = []) {
  return `(() => {
  const known = new Set(${JSON.stringify(icons)});
  const styled = new Set(${JSON.stringify(["data-index", "data-gap", ...styled])});
  const counts = {};
  for (const s of document.querySelectorAll("style[data-vite-dev-id]")) {
    const path = s.getAttribute("data-vite-dev-id");
    if (!/\\.module\\.css/.test(path)) continue;
    for (const m of s.textContent.matchAll(/\\._([A-Za-z0-9]+(?:-[A-Za-z0-9]+)*)_([a-z0-9]{5})_\\d+/g)) {
      const k = m[2] + "|" + path;
      (counts[k] = counts[k] || new Set()).add(m[1]);
    }
  }
  const owners = {}, sizes = {};
  for (const [k, set] of Object.entries(counts)) {
    const [hash, path] = k.split("|");
    if (!(hash in sizes) || set.size > sizes[hash]) { owners[hash] = path; sizes[hash] = set.size; }
  }
  const node = document.querySelector(${JSON.stringify(root)});
  if (!node) return JSON.stringify({ missing: ${JSON.stringify(root)} });
  const clone = node.cloneNode(true);
  const from = node.querySelectorAll("input, textarea"), to = clone.querySelectorAll("input, textarea");
  from.forEach((el, i) => {
    const d = to[i];
    if (el.type === "checkbox" || el.type === "radio") { if (el.checked) d.setAttribute("checked", ""); else d.removeAttribute("checked"); }
    else if (el.tagName === "TEXTAREA") d.textContent = el.value;
    else if (el.value) d.setAttribute("value", el.value);
  });
  for (const svg of clone.querySelectorAll("svg")) {
    /* A look's own glyph: icons.css paints it from the Lucide one's class (D-DS-174). */
    if (svg.hasAttribute("data-own-glyph")) { svg.remove(); continue; }
    const cls = svg.getAttribute("class") || "";
    const names = (cls.match(/lucide-[a-z0-9-]+/g) || []).map((x) => x.slice(7));
    const name = names.find((n) => known.has(n)) || names.find((n) => n !== "icon") || "circle";
    const size = /_large_/.test(cls) ? " lg" : /_medium_/.test(cls) ? " md" : "";
    /* A tone's class stays, so a mark keeps its color (D-DS-153). */
    const tone = cls.match(/_(done|waiting|failed|muted|accent)_/);
    const span = document.createElement("span");
    /* The order iconClass in icon-set.mjs writes: i, i-<name>, size, tone (MOD-330). */
    span.className = "i i-" + name + size + (tone ? " fo-Icon-" + tone[1] : "");
    svg.replaceWith(span);
  }
  for (const el of clone.querySelectorAll("*")) {
    /* A progress fill's share, as a layer scaled to its running total (PERF-090). */
    const keepStyle = /--share/.test(el.getAttribute("style") || "");
    if (!keepStyle) el.removeAttribute("style");
    for (const a of [...el.attributes]) {
      if (a.name.startsWith("data-") && !styled.has(a.name)) el.removeAttribute(a.name);
      if (["tabindex", "aria-activedescendant", "aria-controls", "aria-describedby", "aria-labelledby"].includes(a.name)) el.removeAttribute(a.name);
    }
  }
  return JSON.stringify({ html: clone.innerHTML, owners });
})()`;
}

function app(...args) {
  return execFileSync("pnpm", ["-s", "app", ...args], { cwd: ROOT, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
}

/** Runs the Reach, then takes each part; the app is stopped after. */
function capture(name, parts) {
  const row = screenLists()
    .flatMap((path) => readFileSync(path, "utf8").split("\n"))
    .find((line) => line.startsWith(`| \`${name}\` |`));
  if (!row) throw new Error(`No screen list row for ${name}.`);
  const { scenario, steps } = parseReach(row);
  const icons = knownIcons(readFileSync(ICONS, "utf8"));
  app("start", "--fresh", "--scenario", scenario);
  try {
    const roots = { main: "main", panel: PANEL };
    const out = app("run", ...steps, ...parts.map((part) => `eval ${pageScript(roots[part], icons, styledData(SHEETS.map((sheet) => readFileSync(sheet, "utf8")).join("\n"))).replace(/\n/g, " ")}`));
    const failed = out.split("\n").filter((line) => line.startsWith("FAIL"));
    if (failed.length) throw new Error(`The Reach failed:\n${failed.join("\n").slice(0, 600)}`);
    return parts.map((part, i) => {
      const marker = `${steps.length + i + 1}. eval `;
      const line = out.split("\n").find((l) => l.startsWith(marker));
      const json = line.slice(line.indexOf("})(): ") + "})(): ".length);
      // The run prints a returned string as it is, or quoted as JSON.
      const parsed = JSON.parse(json);
      const got = typeof parsed === "string" ? JSON.parse(parsed) : parsed;
      if (got.missing) throw new Error(`The page has no ${got.missing}.`);
      return { part, body: renameClasses(got.html, got.owners) };
    });
  } finally {
    app("stop");
  }
}

function main() {
  const args = process.argv.slice(2);
  const name = args.find((arg) => !arg.startsWith("--"));
  if (!name) {
    console.log("Usage: pnpm design:capture <screen> [--panel] [--dry]");
    process.exit(2);
  }
  const parts = args.includes("--panel") ? ["main", "panel"] : ["main"];
  const frame = frameFiles(designPaths(ROOT)).find((file) => file.name === name)?.html;
  if (!frame && !args.includes("--dry")) throw new Error(`No frame named ${name}.`);
  const taken = capture(name, parts);
  if (args.includes("--dry")) {
    for (const { part, body } of taken) console.log(`${part}:\n${body}\n`);
    return;
  }
  let html = readFileSync(frame, "utf8");
  for (const { part, body } of taken) html = splice(html, body, part);
  writeFileSync(frame, html);
  console.log(`Wrote ${frame.replace(`${ROOT}/`, "")}. Render it with pnpm design:render ${name}, and read it beside the app.`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
