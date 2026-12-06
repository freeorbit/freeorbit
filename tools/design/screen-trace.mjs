// Freeorbit's trace for the kit's targeted screen run (kit v1.38.0 and up,
// docs/design/screen-runs.md in the kit): which screens the changed part of a
// shared file reaches, where screen-scope.mjs knows only the file.
//
//   a stylesheet  the custom properties and class selectors in the changed
//                 lines, then the rules that use those properties, then the
//                 code that uses those classes, then its screens
//   a script      the exported names the changed lines sit in, then the files
//                 that import those names, then their screens
//
// A changed line in no named thing, such as a reset, an element selector, an
// @media line, a statement at the top of a module, or a re-export, leaves the
// file untraced: unsure means untraced, and its screens stay out of the list.
// What the trace can still miss, a class name built at run time or a style a
// parent hands down, is why the kit keeps every screen it leaves out due.
//
// It reads the code's shape, not any feature. Scripts are read by their lines:
// a top-level statement starts at the line's first column, as every UI file
// here is written, and a line the reader does not know is no named thing.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** Every name a file exports, or every class a stylesheet has. */
export const ALL = "*";
const IDENT = /[A-Za-z_$][\w$]*/g;
const FRAME_CSS = "docs/design/frames/shared/frame.css";
/**
 * An import's clause and source, in either quote, and a side-effect import's
 * source. The clause holds no quote or semicolon, so one match never spans
 * two statements. screen-scope.mjs builds its import graph from the same two.
 */
export const IMPORT_FROM = String.raw`import\s+(type\s+)?([^;"'\`]*?)\s+from\s*["']([^"']+)["']`;
export const IMPORT_BARE = String.raw`import\s*["']([^"']+)["']`;

// --- Changed lines ------------------------------------------------------

/** The changed line numbers of a `git diff -U0`, counted from 1: the old side's and the new side's. */
export function diffLines(diff) {
  const old = [];
  const now = [];
  for (const match of diff.matchAll(/^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/gm)) {
    const [from, count, to, added] = [match[1], match[2] ?? "1", match[3], match[4] ?? "1"].map(Number);
    for (let line = 0; line < count; line++) old.push(from + line);
    for (let line = 0; line < added; line++) now.push(to + line);
  }
  return { old, now };
}

/**
 * A changed file's text before and after, null on a side it is absent from,
 * and its changed lines since `base`. `unknown` is set when git could not
 * give the changed lines, so the file stays untraced.
 */
export function changeOf(path, base, root) {
  const git = (...args) => {
    try {
      return execFileSync("git", args, { cwd: root, encoding: "utf8", maxBuffer: 64 << 20, stdio: ["ignore", "pipe", "ignore"] });
    } catch {
      return null;
    }
  };
  const before = git("show", "--end-of-options", `${base}:${path}`);
  const after = existsSync(join(root, path)) ? readFileSync(join(root, path), "utf8") : null;
  if (before === null) return { before, after, old: [], now: after === null ? [] : after.split("\n").map((_, at) => at + 1) };
  const diff = git("diff", "-U0", "--no-color", "--no-ext-diff", "--end-of-options", base, "--", path);
  if (diff === null) return { before, after, old: [], now: [], unknown: true };
  return { before, after, ...diffLines(diff) };
}

// --- Scripts ------------------------------------------------------------

const DECLARATION = /^(export\s+)?(default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\*?|const|let|var|class|type|interface|enum)\s+([A-Za-z_$][\w$]*)/;

/**
 * A script's top-level statements, each with its lines and what it is: an
 * import with its bindings, a declaration with its name and the name it is
 * exported as, an export list, or other. `owner[line]` is the statement a
 * line sits in, or undefined for a blank line or a comment between them.
 */
export function scriptStatements(text) {
  const lines = text.split("\n");
  const statements = [];
  const owner = [];
  let current = null;
  let comment = false;
  lines.forEach((line, at) => {
    const number = at + 1;
    if (comment) {
      if (line.includes("*/")) comment = false;
      return;
    }
    if (!line.trim()) return;
    if (/^(\/\/|\/\*|\s?\*)/.test(line)) {
      if (line.startsWith("/*") && !line.includes("*/")) comment = true;
      current = null;
      return;
    }
    if (/^[\s}\])]/.test(line) && current) {
      current.end = number;
      owner[number] = current;
      return;
    }
    current = { start: number, end: number, ...kindOf(line) };
    statements.push(current);
    owner[number] = current;
  });
  for (const statement of statements) {
    statement.text = lines.slice(statement.start - 1, statement.end).join("\n");
    if (statement.kind === "import") Object.assign(statement, importParts(statement.text));
  }
  return { statements, owner };
}

function kindOf(line) {
  if (/^import\b/.test(line)) return { kind: "import" };
  if (/^export\s+(type\s+)?(\{|\*)/.test(line)) return { kind: "exports" };
  const declared = line.match(DECLARATION);
  if (declared) return { kind: "declaration", name: declared[3], exported: declared[1] ? (declared[2] ? "default" : declared[3]) : null };
  if (/^export\s+default\b/.test(line)) return { kind: "declaration", name: "default", exported: "default" };
  return { kind: "other" };
}

/** An import's source and the local names it binds; a side-effect import binds none. */
export function importParts(text) {
  const bare = text.match(new RegExp(`^${IMPORT_BARE}`));
  if (bare) return { source: bare[1], bindings: [], sideEffect: true };
  const match = text.match(new RegExp(`^${IMPORT_FROM}`));
  if (!match) return { source: null, bindings: [], sideEffect: true };
  if (match[1]) return { source: match[3], bindings: [], sideEffect: false };
  const clause = match[2];
  const bindings = [];
  const lead = clause.match(/^\s*([A-Za-z_$][\w$]*)/);
  if (lead && lead[1] !== "type") bindings.push(lead[1]);
  const space = clause.match(/\*\s+as\s+([A-Za-z_$][\w$]*)/);
  if (space) bindings.push(space[1]);
  for (const part of clause.match(/\{([^}]*)\}/)?.[1].split(",") ?? []) {
    const name = part.trim();
    if (name && !name.startsWith("type ")) bindings.push(name.split(/\s+as\s+/).pop());
  }
  return { source: match[3], bindings, sideEffect: false };
}

const words = (text) => new Set(text.match(IDENT) ?? []);

/**
 * The exported names a script's changes reach: the declarations its changed
 * lines sit in, and every declaration that names one of those, until none is
 * added. Null when a change is in no named thing, or a statement that is not
 * a declaration names a changed one. `seeds` are local names already changed,
 * such as those the changed lines of the old text sat in.
 */
export function exportsReached(text, lines, seeds = []) {
  const names = namesAt(text, lines);
  if (names === null) return null;
  return exportsUsing(scriptStatements(text).statements, new Set([...seeds, ...names]));
}

/** The local names a text's changed lines sit in, or null when one is in no named thing. */
export function namesAt(text, lines) {
  const { owner } = scriptStatements(text);
  const names = new Set();
  for (const line of lines) {
    const statement = owner[line];
    if (!statement) continue;
    if (statement.kind === "import" && !statement.sideEffect) statement.bindings.forEach((name) => names.add(name));
    else if (statement.kind === "declaration") names.add(statement.name);
    else return null;
  }
  return names;
}

/**
 * The exported names of every declaration that uses a changed name, directly
 * or through another, the changed ones among them. Null when a statement
 * that is not a declaration, such as a top-level call, uses one.
 */
function exportsUsing(statements, changed) {
  const named = statements.map((statement) => ({ statement, words: words(statement.text) }));
  let grew = true;
  while (grew) {
    grew = false;
    for (const { statement, words: used } of named) {
      if (statement.kind === "import" || (statement.kind === "declaration" && changed.has(statement.name))) continue;
      if (![...changed].some((name) => used.has(name))) continue;
      if (statement.kind !== "declaration") return null;
      changed.add(statement.name);
      grew = true;
    }
  }
  return new Set(statements.filter((statement) => statement.kind === "declaration" && statement.exported && changed.has(statement.name)).map((statement) => statement.exported));
}

/**
 * The declarations of a script that use a CSS module's changed classes, by
 * the binding it is imported as: `styles.name`, `styles["name"]`, or the
 * binding used any other way, such as `styles[tone]`, which may be any class.
 * Null when a statement that is not a declaration uses one.
 */
export function classUsers(text, source, classes) {
  const { statements } = scriptStatements(text);
  const bindings = statements.filter((statement) => statement.kind === "import" && statement.source === source).flatMap((statement) => statement.bindings);
  const users = new Set();
  for (const statement of statements) {
    if (statement.kind === "import") continue;
    for (const binding of bindings) {
      const uses = new RegExp(`(?<![\\w$.])${binding.replace(/\$/g, "\\$")}(?![\\w$])(\\s*(?:\\.\\s*([\\w$]+)|\\[\\s*["'\`]([^"'\`]+)["'\`]\\s*\\]))?`, "g");
      for (const use of statement.text.matchAll(uses)) {
        const name = use[2] ?? use[3];
        if (name !== undefined && classes !== ALL && !classes.has(name)) continue;
        if (statement.kind !== "declaration") return null;
        users.add(statement.name);
      }
    }
  }
  return users;
}

// --- Stylesheets --------------------------------------------------------

/** The text with comments blanked and string contents turned to `_`, keeping every line break. */
function blanked(text) {
  let out = "";
  for (let at = 0; at < text.length; at++) {
    const char = text[at];
    if (char === "/" && text[at + 1] === "*") {
      const end = text.indexOf("*/", at + 2);
      const stop = end === -1 ? text.length : end + 2;
      out += text.slice(at, stop).replace(/[^\n]/g, " ");
      at = stop - 1;
    } else if (char === '"' || char === "'") {
      let end = at + 1;
      while (end < text.length && text[end] !== char && text[end] !== "\n") end += text[end] === "\\" ? 2 : 1;
      out += char + text.slice(at + 1, end).replace(/[^\n]/g, "_") + (text[end] ?? "");
      at = end;
    } else out += char;
  }
  return out;
}

/** The classes a selector names, leaving out `:global(...)` and attribute values; null when it uses `:global` some other way. */
export function selectorClasses(selector) {
  let plain = selector.replace(/\[[^\]]*\]/g, "");
  while (/:global\(/.test(plain)) {
    const start = plain.indexOf(":global(");
    let depth = 0;
    let end = start + 7;
    for (; end < plain.length; end++) {
      if (plain[end] === "(") depth++;
      else if (plain[end] === ")" && --depth === 0) break;
    }
    plain = plain.slice(0, start) + plain.slice(end + 1);
  }
  if (plain.includes(":global")) return null;
  return [...plain.matchAll(/\.(-?[_a-zA-Z][\w-]*)/g)].map((match) => match[1]);
}

/**
 * A stylesheet's parts by line. Each part is a rule's selector, a
 * declaration, or a closing brace, with the classes of the rule it is in and
 * its enclosing rules, or `at` for an at-rule's own line or a part inside an
 * at-rule that holds no style rule, such as @font-face or @keyframes. A
 * declaration also has its property and value.
 */
export function cssParts(text) {
  const clean = blanked(text);
  const parts = [];
  const stack = [];
  let buffer = "";
  let lines = new Set();
  let line = 1;
  const top = () => stack.at(-1);
  const emit = (part) => {
    for (const at of lines) (parts[at] ??= []).push(part);
    buffer = "";
    lines = new Set();
  };
  const declaration = () => {
    if (!buffer.trim()) return;
    const block = top();
    const colon = buffer.indexOf(":");
    const property = colon === -1 ? "" : buffer.slice(0, colon).trim();
    if (!block || block.at || buffer.trim().startsWith("@")) emit({ at: true });
    else emit({ classes: block.classes, property, value: colon === -1 ? "" : buffer.slice(colon + 1) });
  };
  for (const char of clean) {
    if (char === "\n") {
      line++;
      buffer += char;
      continue;
    }
    if (char === "{") {
      const prelude = buffer.trim();
      const parent = top();
      let block;
      if (prelude.startsWith("@")) {
        const name = prelude.match(/^@([\w-]+)/)?.[1] ?? "";
        block = { at: !/^(media|supports|layer|container|scope)$/.test(name), classes: parent?.classes ?? [], wrapper: true };
        emit({ at: true });
      } else {
        const own = selectorClasses(prelude);
        const at = parent?.at || own === null;
        block = { at, classes: at ? [] : [...new Set([...(parent?.classes ?? []), ...own])] };
        emit(at ? { at: true } : { classes: block.classes, selector: prelude });
      }
      stack.push(block);
      continue;
    }
    if (char === ";") {
      declaration();
      continue;
    }
    if (char === "}") {
      declaration();
      const block = stack.pop();
      lines.add(line);
      emit(!block || block.at || block.wrapper ? { at: true } : { classes: block.classes, selector: "" });
      continue;
    }
    if (!/\s/.test(char)) lines.add(line);
    buffer += char;
  }
  return parts;
}

/**
 * What a stylesheet's changed lines name: classes and custom properties.
 * Null when a line is in no named thing: an at-rule's line, an element
 * selector, or a declaration in a rule with no class.
 */
export function cssNamed(text, lines) {
  const parts = cssParts(text);
  const classes = new Set();
  const properties = new Set();
  for (const line of lines) {
    for (const part of parts[line] ?? []) {
      if (part.at) return null;
      if (part.property?.startsWith("--")) properties.add(part.property);
      else if (part.classes.length === 0) return null;
      part.classes.forEach((name) => classes.add(name));
    }
  }
  return { classes, properties };
}

/** The declarations in a set of stylesheets that read a custom property, by `var(--name)`. */
function readersOf(property, sheets) {
  const reads = new RegExp(`${property}(?![\\w-])`);
  const out = [];
  for (const [path, parts] of sheets) {
    for (const part of new Set(parts.flat().filter(Boolean))) if (part.value !== undefined && reads.test(part.value)) out.push({ path, part });
  }
  return out;
}

/**
 * Follow changed custom properties to the rules that read them, in these
 * stylesheets: a property read by another property's value adds that one,
 * and one read by a rule adds its classes to that sheet's. ALL when a rule
 * with no class reads one, such as `body`, which shows on every screen.
 */
export function followProperties(properties, sheets, classesBy) {
  const queue = [...properties];
  const seen = new Set(queue);
  while (queue.length) {
    for (const { path, part } of readersOf(queue.pop(), sheets)) {
      if (part.property.startsWith("--")) {
        if (!seen.has(part.property)) queue.push(part.property), seen.add(part.property);
        continue;
      }
      if (part.classes.length === 0) return ALL;
      if (!classesBy.has(path)) classesBy.set(path, new Set());
      part.classes.forEach((name) => classesBy.get(path).add(name));
    }
  }
  return seen;
}

// --- Tracing ------------------------------------------------------------

const isModule = (path) => path.endsWith(".module.css");
const camel = (name) => name.replace(/-([a-z])/g, (_, letter) => letter.toUpperCase());

/**
 * The screens a file's exported names reach: the screens that open on the
 * file's own folder, and those of every file that imports one of the names,
 * or the file whole. Never more than the file's own reach.
 */
export function screensOfNames(file, names, ctx) {
  const own = ctx.reachOfFile(file);
  if (!own) return [];
  if (names === ALL) return own.names;
  const out = new Set();
  for (const screen of ctx.reach) if (screen.entries.has(file)) out.add(screen.name);
  if (names.size) {
    for (const [user, used] of ctx.uses().get(file) ?? []) {
      if (used !== ALL && ![...used].some((name) => names.has(name))) continue;
      for (const name of ctx.reachOfFile(user)?.names ?? []) out.add(name);
    }
  }
  const within = new Set(own.names);
  return [...out].filter((name) => within.has(name));
}

/** The screens a CSS module's classes reach, through the scripts that import it. */
function screensOfClasses(module, classes, ctx) {
  const wanted = classes === ALL ? ALL : new Set([...classes].flatMap((name) => [name, camel(name)]));
  const out = new Set();
  for (const user of ctx.by.get(module) ?? []) {
    const text = ctx.files.get(user) ?? "";
    const source = scriptStatements(text).statements.find((statement) => statement.kind === "import" && ctx.resolve(user, statement.source) === module)?.source;
    const users = source === undefined ? null : classUsers(text, source, wanted);
    const names = users === null ? ALL : exportsUsing(scriptStatements(text).statements, users);
    for (const name of screensOfNames(user, names ?? ALL, ctx)) out.add(name);
  }
  return out;
}

/** The scripts that name a custom property, such as an inline style or a computed-style read. */
function scriptsReading(properties, ctx) {
  const reads = [...properties].map((property) => new RegExp(`${property}(?![\\w-])`));
  return [...ctx.files].filter(([path, text]) => /\.tsx?$/.test(path) && reads.some((read) => read.test(text))).map(([path]) => path);
}

/** What a stylesheet's change names on both sides, the old text's changed lines and the new's; null when either side names nothing. */
function namedInChange(change) {
  const classes = new Set();
  const properties = new Set();
  for (const [text, lines] of [[change.before, change.old], [change.after, change.now]]) {
    if (text === null || lines.length === 0) continue;
    const found = cssNamed(text, lines);
    if (!found) return null;
    found.classes.forEach((name) => classes.add(name));
    found.properties.forEach((name) => properties.add(name));
  }
  return { classes, properties };
}

function traceAppStyles(path, change, ctx) {
  const named = namedInChange(change);
  if (!named) return null;
  const { classes, properties } = named;
  // A class in a global stylesheet is used by name anywhere, so it is not traced.
  if (classes.size && !isModule(path)) return null;
  const classesBy = new Map(classes.size ? [[path, classes]] : []);
  const read = followProperties(properties, ctx.sheets(), classesBy);
  if (read === ALL) return ctx.reachOfFile(path)?.names ?? [];
  const out = new Set();
  for (const [module, names] of classesBy) {
    if (!isModule(module)) return ctx.reachOfFile(path)?.names ?? [];
    for (const name of screensOfClasses(module, names, ctx)) out.add(name);
  }
  for (const script of scriptsReading(read, ctx)) for (const name of ctx.reachOfFile(script)?.names ?? []) out.add(name);
  return [...out];
}

function traceFrameStyles(change, ctx) {
  const named = namedInChange(change);
  if (!named) return null;
  const classesBy = new Map([[FRAME_CSS, named.classes]]);
  const read = followProperties(named.properties, new Map([[FRAME_CSS, cssParts(change.after ?? "")]]), classesBy);
  if (read === ALL) return ctx.reachOfFile(FRAME_CSS)?.names ?? [];
  const tokens = [...classesBy.get(FRAME_CSS), ...read].map((token) => new RegExp(`(?<![\\w-])${token.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(?![\\w-])`));
  const out = new Set();
  for (const [doc, text] of ctx.frameDocs()) {
    if (!tokens.some((token) => token.test(text))) continue;
    // The shell's script is in every frame.
    const names = doc.includes("/shared/") ? ctx.reachOfFile(FRAME_CSS)?.names : ctx.reachOfFile(doc)?.names;
    for (const name of names ?? []) out.add(name);
  }
  return [...out];
}

function traceScript(change, ctx, path) {
  if (change.after === null) return null;
  const seeds = change.before === null || change.old.length === 0 ? new Set() : namesAt(change.before, change.old);
  if (seeds === null) return null;
  const names = exportsReached(change.after, change.now, seeds);
  return names === null ? null : screensOfNames(path, names, ctx);
}

/** The screens the changed part of one shared file reaches, or null when it cannot be traced. */
export function traceFile(path, ctx) {
  const change = ctx.changeOf(path);
  if (change.after === null || change.unknown) return null;
  if (path === FRAME_CSS) return traceFrameStyles(change, ctx);
  if (path.startsWith("docs/")) return null;
  if (path.endsWith(".css")) return traceAppStyles(path, change, ctx);
  if (/\.tsx?$/.test(path)) return traceScript(change, ctx, path);
  return null;
}

/**
 * The kit's targeted list and untraced files for these changed files: each
 * screen a light file reaches, and each deep file's traced screens; a deep
 * file that cannot be traced is untraced, and adds none.
 */
export function traceLists(changed, ctx) {
  const targeted = new Map();
  const untraced = [];
  const add = (name, file) => targeted.set(name, [...(targeted.get(name) ?? []), file]);
  for (const path of changed) {
    const found = ctx.reachOfFile(path);
    if (!found) continue;
    if (found.kind === "light") {
      found.names.forEach((name) => add(name, path));
      continue;
    }
    const names = traceFile(path, ctx);
    if (names === null) {
      untraced.push(path);
      continue;
    }
    const within = new Set(found.names);
    for (const name of new Set(names)) if (within.has(name)) add(name, path);
  }
  return { targeted, untraced };
}
