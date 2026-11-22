#!/usr/bin/env node
// Looks and themes (APP-39 to APP-43): what a look could not reach today.
// A look changes only token values, so every value that is not a token is a
// place a look cannot touch. This lists them as facts, by kind and by file,
// for a person to judge. It changes nothing.
//
//   node tools/design/theme-audit.mjs            the summary and the worst files
//   node tools/design/theme-audit.mjs --all      every value, file by file
//   node tools/design/theme-audit.mjs --json     the same as data
//   node tools/design/theme-audit.mjs --check    fail on a raw look value (CS-THEME), less theme-allow.json
//
// The check, in pnpm check, covers the ui-kit, the app, every plugin, and
// frame.css. A value inside a token's fallback, such as
// var(--button-fill, ...), does not count. It also fails (D-DS-066):
//   - a raw size in a ui-kit piece, where a control's size is a token;
//   - more raw sizes in the app or a plugin than theme-allow.json's `sizes`
//     counts, so a page's layout sizes can fall and never rise;
//   - a token read with no fallback that no file defines.
// frame.css's sizes wait for chunk 39a, which ends its copy of the pieces.

import { readFileSync, readdirSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = resolve(import.meta.dirname, "../..");

/** The kinds of value a look would set, by the CSS properties that hold them. */
export const KINDS = {
  corners: /^border(-[a-z]+)*-radius$/,
  borders: /^(border|border-(top|right|bottom|left)|outline)(-width)?$/,
  shadows: /^box-shadow$/,
  spacing: /^(padding|margin|gap|row-gap|column-gap)(-[a-z]+)*$/,
  sizes: /^(min-|max-)?(height|width)$/,
  type: /^(font-size|font-weight|line-height|letter-spacing|font-family)$/,
  motion: /^(transition|animation)(-[a-z]+)*$/,
  colors: /^(color|background|background-color|border-color|fill|stroke)$/,
};

function walk(dir, end) {
  let out = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === "node_modules" || entry.name.startsWith(".")) continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out = out.concat(walk(path, end));
    else if (entry.name.endsWith(end)) out.push(path);
  }
  return out;
}

/** Each declaration in a style file, with the rule it sits in. */
export function declarations(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const out = [];
  for (const rule of clean.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    const selector = rule[1].trim().replace(/\s+/g, " ");
    for (const decl of rule[2].matchAll(/([a-z-]+)\s*:\s*([^;]+);?/g)) {
      out.push({ selector, property: decl[1], value: decl[2].trim() });
    }
  }
  return out;
}

/**
 * Whether a value holds a raw amount a look could not change: a length, a
 * percent corner, a time, a number weight, or a color. 0, auto, inherit,
 * none, and values made of tokens only do not count.
 */
export function rawPart(property, value) {
  const tokens = withoutCalls(value, "var");
  const bare = withoutCalls(tokens, "color-mix").replace(/calc\(|\)/g, " ");
  if (/^(colors)$/.test(kindOf(property) ?? "")) {
    return /#[0-9a-f]{3,8}\b|rgba?\(|hsla?\(|\b(white|black)\b/i.test(tokens) ? value : null;
  }
  if (property === "font-weight") return /\b[1-9]00\b/.test(bare) ? value : null;
  if (property === "line-height") return /\b\d*\.?\d+(px)?\b/.test(bare) && !/^(normal|inherit)$/.test(value) ? value : null;
  // A percent inside color-mix, dropped above, is a color weight, not a size.
  const sized = bare;
  return /(^|[\s(,-])(\d*\.?\d+)(px|rem|em|%|ms|s)(?![\w-])/.test(sized) ? value : null;
}

/** A value with every call of one function taken out, nested ones included, such as a token with a fallback. */
function withoutCalls(value, name) {
  let out = "";
  let i = 0;
  while (i < value.length) {
    if (value.startsWith(`${name}(`, i) && !/[\w-]/.test(value[i - 1] ?? "")) {
      let depth = 0;
      let j = i + name.length;
      for (; j < value.length; j++) {
        if (value[j] === "(") depth++;
        else if (value[j] === ")" && --depth === 0) break;
      }
      i = j + 1;
      out += " ";
    } else {
      out += value[i++];
    }
  }
  return out;
}

export function kindOf(property) {
  return Object.keys(KINDS).find((kind) => KINDS[kind].test(property)) ?? null;
}

/** Where a style file sits: the ui-kit, the frames, the app, or a plugin. */
function areaOf(file) {
  if (file.startsWith("packages/ui-kit/")) return "ui-kit";
  if (file.startsWith("docs/design/frames/")) return "frames";
  if (file.startsWith("apps/desktop/")) return "app";
  const plugin = file.match(/^plugins\/([^/]+)\//);
  return plugin ? plugin[1] : "other";
}

export function audit(root = ROOT) {
  const files = [
    ...walk(join(root, "packages/ui-kit/src"), ".css"),
    ...walk(join(root, "apps/desktop/src"), ".css"),
    ...walk(join(root, "plugins"), ".module.css"),
    join(root, "docs/design/frames/shared/frame.css"),
  ];
  const found = [];
  for (const path of files) {
    const file = relative(root, path);
    if (file.endsWith("tokens.css")) continue;
    for (const decl of declarations(readFileSync(path, "utf8"))) {
      const kind = kindOf(decl.property);
      if (!kind || !rawPart(decl.property, decl.value)) continue;
      found.push({ file, area: areaOf(file), kind, ...decl });
    }
  }
  const tokens = readFileSync(join(root, "packages/ui-kit/src/tokens.css"), "utf8");
  const defined = [...new Set([...tokens.matchAll(/(--[\w-]+)\s*:/g)].map((m) => m[1]))];
  const used = new Map(defined.map((token) => [token, 0]));
  for (const path of files) {
    for (const m of readFileSync(path, "utf8").matchAll(/var\((--[\w-]+)/g)) if (used.has(m[1])) used.set(m[1], used.get(m[1]) + 1);
  }
  const inline = [];
  for (const path of [...walk(join(root, "apps/desktop/src"), ".tsx"), ...walk(join(root, "plugins"), ".tsx"), ...walk(join(root, "packages/ui-kit/src"), ".tsx")]) {
    const text = readFileSync(path, "utf8");
    for (const m of text.matchAll(/style=\{\{([^}]*)\}\}/g)) inline.push({ file: relative(root, path), style: m[1].trim() });
  }
  const scripts = [...walk(join(root, "apps/desktop/src"), ".tsx"), ...walk(join(root, "plugins"), ".tsx"), ...walk(join(root, "packages/ui-kit/src"), ".tsx")];
  const sources = [...files, join(root, "docs/design/frames/shared/icons.css"), ...scripts].map((path) => ({ file: relative(root, path), text: readFileSync(path, "utf8") }));
  return { found, tokens: { defined: defined.length, unused: [...used].filter(([, n]) => n === 0).map(([t]) => t) }, inline, undefinedTokens: undefinedTokens(sources), strayBreakpoints: strayBreakpoints(sources.filter((source) => source.file.endsWith(".css"))) };
}

/** The one breakpoint, in pixels (docs/design/spacing.md, D-DS-096). A media query cannot read a token. */
const BREAKPOINT = 1100;

/**
 * Each width media query that is not the one breakpoint: `max-width` at the
 * breakpoint, or `min-width` one pixel over it. The range form, such as
 * `width <= 900px`, fails whatever its value, so every query reads the same
 * way. A container query is a piece's own and is not checked.
 */
export function strayBreakpoints(sources, breakpoint = BREAKPOINT) {
  const problems = [];
  for (const { file, text } of sources) {
    for (const m of text.matchAll(/@media[^{]*\(([^)]*\bwidth\s*[<>][^)]*|[^)]*[<>]=?\s*width\b[^)]*)\)/g)) {
      problems.push(`${file}: @media (${m[1].trim()}) is in the range form; write max-width: ${breakpoint}px (docs/design/spacing.md)`);
    }
    for (const m of text.matchAll(/@media[^{]*\((min|max)-width:\s*([^)]+)\)/g)) {
      const right = m[1] === "max" ? `${breakpoint}px` : `${breakpoint + 1}px`;
      if (m[2].trim() !== right) problems.push(`${file}: @media (${m[1]}-width: ${m[2].trim()}) is not the breakpoint; write ${right} (docs/design/spacing.md)`);
    }
  }
  return problems;
}

/**
 * Each token a style reads with no fallback that nothing defines. A style
 * defines one as `--name: value`, and a component by naming it in a style
 * object, such as `"--split-start"`.
 */
export function undefinedTokens(sources) {
  const defined = new Set();
  for (const { file, text } of sources) {
    const clean = text.replace(/\/\*[\s\S]*?\*\//g, "");
    const names = file.endsWith(".css") ? clean.matchAll(/(--[\w-]+)\s*:/g) : clean.matchAll(/["'`](--[\w-]+)["'`]/g);
    for (const m of names) defined.add(m[1]);
  }
  const out = [];
  for (const { file, text } of sources) {
    if (!file.endsWith(".css")) continue;
    const clean = text.replace(/\/\*[\s\S]*?\*\//g, "");
    for (const m of clean.matchAll(/var\(\s*(--[\w-]+)\s*\)/g)) {
      if (!defined.has(m[1]) && !out.some((o) => o.file === file && o.token === m[1])) out.push({ file, token: m[1] });
    }
  }
  return out;
}

/** Whether a size holds a raw length. A percent or a share of the window places a thing; it sizes no control. */
export function rawLength(value) {
  return /(^|[\s(,-])(\d*\.?\d+)(px|rem|em)(?![\w-])/.test(withoutCalls(value, "var"));
}

/**
 * The size and token problems (D-DS-066): a raw size in a ui-kit piece, more
 * raw sizes in an area's pages than its count in `sizes`, and a token read
 * that nothing defines. `allow` is theme-allow.json.
 */
export function checkSizes(result, allow) {
  const values = allow.values ?? {};
  const sized = result.found.filter((f) => f.kind === "sizes" && rawLength(f.value) && !values[`${f.file} ${f.selector} ${f.property}`]);
  const out = sized
    .filter((f) => f.area === "ui-kit")
    .map((f) => `${f.file}: ${f.selector} { ${f.property}: ${f.value} } is a raw size in a ui-kit piece. Use a size token, or the piece's own with its default (docs/design/spacing.md).`);
  const areas = [...new Set(sized.map((f) => f.area))].filter((area) => area !== "ui-kit" && area !== "frames");
  for (const area of areas) {
    const count = sized.filter((f) => f.area === area).length;
    const limit = (allow.sizes ?? {})[area] ?? 0;
    if (count > limit) out.push(`${area}: ${count} raw sizes in its page styles, over the ${limit} counted in theme-allow.json. Use a layout piece or a token; raise the count only with a decision.`);
  }
  for (const u of result.undefinedTokens ?? []) {
    if (!(allow.tokens ?? {})[u.token]) out.push(`${u.file}: reads ${u.token}, which no file defines.`);
  }
  return out;
}

/** The raw look values the check fails on: every kind but sizes, which `checkSizes` holds, less the allowed ones. */
export function checkLooks(result, allow) {
  return result.found
    .filter((f) => f.kind !== "sizes" && !allow[`${f.file} ${f.selector} ${f.property}`])
    .map((f) => `${f.file}: ${f.selector} { ${f.property}: ${f.value} } is a raw ${f.kind} value. Use a token (CS-THEME, docs/design/theming.md).`);
}

function count(list, key) {
  const out = {};
  for (const item of list) out[item[key]] = (out[item[key]] ?? 0) + 1;
  return out;
}

function main() {
  const result = audit();
  if (process.argv.includes("--check")) {
    const allowed = JSON.parse(readFileSync(join(import.meta.dirname, "theme-allow.json"), "utf8"));
    const problems = [...checkLooks(result, allowed.values), ...checkSizes(result, allowed), ...result.strayBreakpoints];
    for (const problem of problems) console.log(problem);
    console.log(problems.length === 0 ? "Every look value is a token." : `${problems.length} to fix, or to allow in tools/design/theme-allow.json with a reason.`);
    process.exit(problems.length === 0 ? 0 : 1);
  }
  if (process.argv.includes("--json")) {
    console.log(JSON.stringify(result, null, 1));
    return;
  }
  const areas = [...new Set(result.found.map((f) => f.area))];
  const kinds = Object.keys(KINDS);
  console.log(`Raw values a look could not change: ${result.found.length}\n`);
  console.log(["area", ...kinds, "all"].join("\t"));
  for (const area of areas) {
    const mine = result.found.filter((f) => f.area === area);
    const by = count(mine, "kind");
    console.log([area, ...kinds.map((k) => by[k] ?? 0), mine.length].join("\t"));
  }
  console.log(`\nTokens: ${result.tokens.defined} defined, ${result.tokens.unused.length} unused: ${result.tokens.unused.join(", ") || "none"}`);
  console.log(`Inline styles in components: ${result.inline.length}`);
  const files = Object.entries(count(result.found, "file")).sort((a, b) => b[1] - a[1]);
  console.log("\nMost raw values, by file:");
  for (const [file, n] of files.slice(0, process.argv.includes("--all") ? files.length : 15)) console.log(`  ${n}\t${file}`);
  if (process.argv.includes("--all")) {
    for (const f of result.found) console.log(`${f.file}\t${f.kind}\t${f.selector}\t${f.property}: ${f.value}`);
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
