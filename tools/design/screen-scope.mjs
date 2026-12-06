// Freeorbit's screen scope for the kit's screen review (`screens.scope` in
// .workflow/config.json, run by `wf screens scope`): which screens a change
// reaches, split into a light list and a deep list.
//
// A changed file reaches a screen when the screen's page imports it, directly
// or through others. A frame's HTML or PNG reaches that frame. The shell, the
// tokens, and the shared frame styles reach every screen.
//
//   light  a file that reaches the screens of one place: one page, one route,
//          or one frame, so it is quick to check
//   deep   a file that reaches screens in more than one place
//
// It reads the repo's folders, imports, and each screen's Reach, so it knows
// no feature. The layout it reads is Freeorbit's: the app in apps/desktop, the
// ui-kit and other packages in packages, and each plugin's UI in
// plugins/<id>/ui.

import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, normalize } from "node:path";

import { parseReach } from "freeorbit-workflow/lib/screens/list.mjs";

import { ALL, changeOf, cssParts, IMPORT_BARE, IMPORT_FROM, scriptStatements, traceLists } from "./screen-trace.mjs";

const REPO = join(import.meta.dirname, "../..");
// The generated shared files reach no screen of their own: the pieces page is
// on none, and kit.css and pages.css are rebuilt from styles that already
// carry their reach, so one page's style is not every screen's (MOD-302).
const NOT_UI = /(\.test\.(ts|tsx|mjs)$|\/bindings\.ts$|\.d\.ts$|^docs\/design\/frames\/shared\/(pieces\.html|kit\.css|pages\.css)$)/;
/** Files that every screen shows, whatever imports them. */
const EVERY = /^(packages\/ui-kit\/src\/tokens\.css|apps\/desktop\/src\/(app\/)?[^/]+\.css|docs\/design\/frames\/shared\/)/;
/** The shell, mounted on every screen. Its imports reach every screen too. */
const SHELL = "apps/desktop/src/shell/Shell.tsx";
/**
 * The debug app's gallery (D-DS-111). It imports every piece and parts of the
 * shell, so it only adds its own screens to a file's reach, and never stands
 * in for the pages that show that file.
 */
const GALLERY = "apps/desktop/src/gallery/";
const FRAME = /^docs\/design\/(?:frames\/(?!shared\/)[^/]+\/(?:[^/]+\/)?([^/]+)\.html|review\/[^/]+\/(?:[^/]+\/)?([^/]+)\.png)$/;
const PLUGIN_UI = /^plugins\/([^/]+)\/ui\/src\//;
const PLUGIN_ENTRY = /^plugins\/[^/]+\/ui\/src\/index\.ts$/;
const APP_FILE = /^apps\/desktop\/src\/.+\.(tsx?|css)$/;
const SOURCE = /\.(tsx?|css)$/;
const UI_ROOTS = ["apps/desktop/src", "packages", "plugins"];

// --- Imports ------------------------------------------------------------

/** Every UI source file under the roots, as repo paths with their text. */
export function readSources(repo = REPO) {
  const files = new Map();
  const walk = (dir) => {
    for (const name of readdirSync(join(repo, dir))) {
      if (name === "node_modules" || name === "dist" || name === "target") continue;
      const path = `${dir}/${name}`;
      if (statSync(join(repo, path)).isDirectory()) walk(path);
      else if (SOURCE.test(name)) files.set(path, readFileSync(join(repo, path), "utf8"));
    }
  };
  for (const root of UI_ROOTS) if (existsSync(join(repo, root))) walk(root);
  return files;
}

/** Each workspace package's name and its exports, as repo paths. */
export function readPackages(repo = REPO) {
  const found = {};
  for (const dir of ["packages"]) {
    if (!existsSync(join(repo, dir))) continue;
    for (const name of readdirSync(join(repo, dir))) {
      const file = join(repo, dir, name, "package.json");
      if (!existsSync(file)) continue;
      const pkg = JSON.parse(readFileSync(file, "utf8"));
      const exports = typeof pkg.exports === "object" ? pkg.exports : { ".": pkg.main };
      for (const [sub, target] of Object.entries(exports)) {
        if (typeof target !== "string") continue;
        found[sub === "." ? pkg.name : `${pkg.name}/${sub.slice(2)}`] = normalize(`${dir}/${name}/${target}`);
      }
    }
  }
  return found;
}

/** The file an import names, or null for a package outside the repo. */
function resolve(from, spec, files, packages) {
  if (packages[spec]) return packages[spec];
  if (!spec.startsWith(".")) return null;
  const base = normalize(join(dirname(from), spec));
  for (const path of [base, `${base}.ts`, `${base}.tsx`, `${base}/index.ts`]) if (files.has(path)) return path;
  return null;
}

/** Names a file passes on from others: `export { a } from "./x"` and `export * from "./y"`. */
function reExports(path, files, packages) {
  const text = files.get(path) ?? "";
  const named = new Map();
  const star = [];
  for (const match of text.matchAll(/export\s+(type\s+)?\{([^}]*)\}\s*from\s*["']([^"']+)["']/g)) {
    if (match[1]) continue;
    const target = resolve(path, match[3], files, packages);
    if (!target) continue;
    for (const part of match[2].split(",")) {
      const name = part.trim().replace(/^type\s+/, "").split(/\s+as\s+/).pop();
      if (name && !part.trim().startsWith("type ")) named.set(name, target);
    }
  }
  for (const match of text.matchAll(/export\s+\*\s+from\s*["']([^"']+)["']/g)) {
    const target = resolve(path, match[1], files, packages);
    if (target) star.push(target);
  }
  return { named, star };
}

/** The files behind names imported from `path`, following re-exports. */
function behind(path, names, files, packages, seen = new Set()) {
  if (seen.has(path)) return [];
  seen.add(path);
  const { named, star } = reExports(path, files, packages);
  if (named.size === 0 && star.length === 0) return [path];
  const out = new Set();
  for (const name of names) {
    const target = named.get(name);
    if (target) for (const file of behind(target, [name], files, packages, seen)) out.add(file);
    else if (declares(files.get(path) ?? "", name)) out.add(path);
    else for (const target of star) for (const file of behind(target, [name], files, packages, new Set(seen))) out.add(file);
  }
  return [...out];
}

const exported = new Map();

/** Whether a file declares an export of that name itself, beside what it re-exports; read as screen-trace.mjs reads statements. */
function declares(text, name) {
  if (!exported.has(text)) exported.set(text, new Set(scriptStatements(text).statements.map((statement) => statement.exported).filter(Boolean)));
  return exported.get(text).has(name);
}

/** What each file imports, as the files that hold what it uses. Type-only imports are left out. */
export function importGraph(files, packages) {
  const graph = new Map();
  for (const [path, text] of files) {
    const deps = new Set();
    for (const match of text.matchAll(new RegExp(IMPORT_FROM, "g"))) {
      if (match[1]) continue;
      const target = resolve(path, match[3], files, packages);
      if (!target) continue;
      const names = (match[2].match(/\{([^}]*)\}/)?.[1] ?? "")
        .split(",")
        .map((part) => part.trim())
        .filter((part) => part && !part.startsWith("type "))
        .map((part) => part.split(/\s+as\s+/)[0]);
      const whole = !match[2].trim().startsWith("{");
      if (whole || names.length === 0) deps.add(target);
      for (const file of behind(target, names, files, packages)) deps.add(file);
    }
    for (const match of text.matchAll(new RegExp(IMPORT_BARE, "g"))) {
      const target = resolve(path, match[1], files, packages);
      if (target) deps.add(target);
    }
    graph.set(path, deps);
  }
  return graph;
}

/** Where an imported name is declared, following re-exports: each file and the name it has there. */
function origins(path, name, files, packages, seen = new Set()) {
  if (seen.has(path)) return [];
  seen.add(path);
  const text = files.get(path) ?? "";
  for (const match of text.matchAll(/export\s+(type\s+)?\{([^}]*)\}\s*from\s*["']([^"']+)["']/g)) {
    if (match[1]) continue;
    for (const part of match[2].split(",")) {
      const [inner, outer = inner] = part.trim().split(/\s+as\s+/);
      if (outer !== name || inner.startsWith("type ")) continue;
      const target = resolve(path, match[3], files, packages);
      return target ? origins(target, inner, files, packages, seen) : [];
    }
  }
  const star = [...text.matchAll(/export\s+\*\s+from\s*["']([^"']+)["']/g)].map((match) => resolve(path, match[1], files, packages)).filter(Boolean);
  if (star.length === 0 || declares(text, name)) return [[path, name]];
  return star.flatMap((target) => origins(target, name, files, packages, new Set(seen)));
}

/**
 * Which names each file's importers use from it: a map from a file to its
 * importers, each with the set of names it imports, or ALL for a default,
 * namespace, or side-effect import. Type-only imports are left out.
 */
export function importUses(files, packages) {
  const uses = new Map();
  const note = (target, user, name) => {
    if (!uses.has(target)) uses.set(target, new Map());
    const by = uses.get(target);
    if (name === ALL || by.get(user) === ALL) by.set(user, ALL);
    else by.set(user, new Set([...(by.get(user) ?? []), name]));
  };
  for (const [path, text] of files) {
    if (!/\.tsx?$/.test(path)) continue;
    for (const match of text.matchAll(new RegExp(IMPORT_FROM, "g"))) {
      if (match[1]) continue;
      const target = resolve(path, match[3], files, packages);
      if (!target) continue;
      const braces = match[2].match(/\{([^}]*)\}/);
      if (!match[2].trim().startsWith("{") || !braces) note(target, path, ALL);
      for (const part of braces?.[1].split(",") ?? []) {
        const name = part.trim().split(/\s+as\s+/)[0];
        if (!name || name.startsWith("type ")) continue;
        for (const [file, inner] of origins(target, name, files, packages)) note(file, path, inner);
      }
    }
    for (const match of text.matchAll(new RegExp(IMPORT_BARE, "g"))) {
      const target = resolve(path, match[1], files, packages);
      if (target) note(target, path, ALL);
    }
  }
  return uses;
}

/** The files reached from the entries. A plugin's own entry is a boundary the app does not cross. */
export function closure(entries, graph) {
  const out = new Set();
  const todo = [...entries];
  while (todo.length) {
    const path = todo.pop();
    if (out.has(path)) continue;
    out.add(path);
    for (const dep of graph.get(path) ?? []) if (!PLUGIN_ENTRY.test(dep)) todo.push(dep);
  }
  return out;
}

// --- Places -------------------------------------------------------------

/** The files a place opens on: a plugin part's folder (the overview is `pages/overview/`), or an app route's folder. */
export function entriesOf(place, files) {
  if (!place) return [];
  const [plugin, part] = place.split("|");
  if (part) return [...files.keys()].filter((path) => path.startsWith(`plugins/${plugin}/ui/src/pages/${part}/`));
  const route = place.match(/^#\/([^/?]+)/)?.[1]?.toLowerCase();
  if (!route) return [];
  if (route === "gallery") return [...files.keys()].filter((path) => path.startsWith(GALLERY));
  return [...files.keys()].filter((path) => {
    const rest = path.match(/^apps\/desktop\/src\/routes\/(.+)$/)?.[1];
    return rest !== undefined && rest.toLowerCase().startsWith(route);
  });
}

/**
 * What every screen shows from the shell: its own files, and the files it
 * imports directly with their styles. What those import in turn, such as the
 * guide inside the assistant panel, reaches only the pages that use it, since
 * the panel and the dialogs are hidden on most screens.
 */
export function shellFiles(graph) {
  const direct = [...(graph.get(SHELL) ?? [])].filter((path) => !PLUGIN_ENTRY.test(path));
  const styles = direct.flatMap((path) => [...(graph.get(path) ?? [])].filter((dep) => dep.endsWith(".css")));
  return new Set([SHELL, ...direct, ...styles]);
}

/** Each screen's name, its place, and the files its page reaches. */
export function screenReach(screens, files, graph) {
  const shell = shellFiles(graph);
  return screens.map((screen) => {
    const place = placeOf(parseReach(screen.reach)) ?? "";
    const entries = entriesOf(place, files);
    return { name: screen.name, place, gallery: place.startsWith("#/gallery/"), entries: new Set(entries), files: closure(entries, graph), shell };
  });
}

/** Who imports each file. */
export function importers(graph) {
  const out = new Map();
  for (const [path, deps] of graph) for (const dep of deps) out.set(dep, [...(out.get(dep) ?? []), path]);
  return out;
}

/**
 * The screens a changed file reaches, and whether it is light or deep. Null
 * when it reaches none. A file no screen reaches directly, such as a card in
 * the assistant panel, takes the reach of the files that import it.
 */
export function reachOfFile(path, reach, by = new Map()) {
  if (NOT_UI.test(path)) return null;
  const gallery = reach.filter((screen) => screen.gallery && (path.startsWith(GALLERY) || screen.files.has(path))).map((screen) => screen.name);
  if (path.startsWith(GALLERY)) return gallery.length ? { kind: "deep", names: gallery } : null;
  const pages = pagesReached(path, reach, by);
  if (gallery.length === 0) return pages;
  return { kind: pages?.kind ?? "deep", names: [...new Set([...(pages?.names ?? []), ...gallery])] };
}

function pagesReached(path, reach, by, seen = new Set(), top = true) {
  if (NOT_UI.test(path)) return null;
  const found = directReach(path, reach);
  if (found || seen.has(path)) return found;
  seen.add(path);
  const names = new Set();
  let deep = false;
  for (const parent of by.get(path) ?? []) {
    if (parent.startsWith(GALLERY)) continue;
    const up = pagesReached(parent, reach, by, seen, false);
    if (!up) continue;
    up.names.forEach((name) => names.add(name));
    deep ||= up.kind === "deep";
  }
  if (names.size) return { kind: deep ? "deep" : "light", names: [...names] };
  // An app file no page reaches, such as the router or the part wrapper, frames every page.
  if (top && APP_FILE.test(path)) return { kind: "deep", names: reach.map((screen) => screen.name) };
  return null;
}

function directReach(path, reach) {
  if (NOT_UI.test(path)) return null;
  const frame = path.match(FRAME);
  if (frame) {
    const names = reach.filter((screen) => screen.name === (frame[1] ?? frame[2])).map((screen) => screen.name);
    return names.length ? { kind: "light", names } : null;
  }
  if (EVERY.test(path) || reach.some((screen) => screen.shell.has(path))) {
    return { kind: "deep", names: reach.map((screen) => screen.name) };
  }
  let hit = reach.filter((screen) => !screen.gallery && screen.files.has(path));
  const plugin = path.match(PLUGIN_UI);
  // A plugin file no page imports, such as its entry, reaches that plugin's screens.
  if (hit.length === 0 && plugin) hit = reach.filter((screen) => screen.place.startsWith(`${plugin[1]}|`));
  if (hit.length === 0) return null;
  const places = new Set(hit.map((screen) => screen.place));
  return { kind: places.size > 1 ? "deep" : "light", names: hit.map((screen) => screen.name) };
}

/** The light and deep lists for these changed files, with the files that put each screen there. */
export function changedLists(changed, reach, by = new Map()) {
  const light = new Map();
  const deep = new Map();
  for (const path of changed) {
    const found = reachOfFile(path, reach, by);
    if (!found) continue;
    const list = found.kind === "light" ? light : deep;
    for (const name of found.names) list.set(name, [...(list.get(name) ?? []), path]);
  }
  for (const name of light.keys()) if (deep.has(name)) light.delete(name);
  return { light, deep };
}

// --- Git ----------------------------------------------------------------

function git(root, ...args) {
  return execFileSync("git", args, { cwd: root, encoding: "utf8" }).split("\n").filter(Boolean);
}

/** Files changed since a commit, plus uncommitted and untracked ones. */
export function changedSince(base, root = REPO) {
  return [...new Set([...git(root, "diff", "--name-only", base), ...git(root, "ls-files", "--others", "--exclude-standard")])];
}

/** Where a screen opens, as "plugin|part" or an app route such as "#/settings", from its first `go`. */
export function placeOf(reach) {
  const go = reach?.steps.find((step) => step.startsWith("go "))?.slice(3).trim();
  if (!go) return null;
  const part = go.match(/^#\/plugins\/([^/?]+)\/([^/?]+)/);
  if (part) return `${part[1]}|${part[2]}`;
  const plugin = go.match(/^#\/plugins\/([^/?]+)$/);
  if (plugin) return `${plugin[1]}|overview`;
  return go;
}

/** The frames' HTML and the shell script every frame runs, as repo paths with their text, for tracing frame.css. */
export function frameDocs(repo = REPO) {
  const docs = new Map();
  const walk = (dir) => {
    for (const name of readdirSync(join(repo, dir))) {
      const path = `${dir}/${name}`;
      if (statSync(join(repo, path)).isDirectory()) walk(path);
      else if (path.endsWith(".html") && !path.includes("/shared/")) docs.set(path, readFileSync(join(repo, path), "utf8"));
      else if (path.endsWith(".js") && path.includes("/shared/")) docs.set(path, readFileSync(join(repo, path), "utf8"));
    }
  };
  if (existsSync(join(repo, "docs/design/frames"))) walk("docs/design/frames");
  return docs;
}

/** What the trace reads, built once for a lists() call and read lazily. */
export function traceContext({ root = REPO, base, files, packages, reach, by }) {
  const once = (make) => {
    let value;
    return () => (value ??= make());
  };
  return {
    root,
    files,
    reach,
    by,
    reachOfFile: (path) => reachOfFile(path, reach, by),
    resolve: (from, spec) => resolve(from, spec, files, packages),
    changeOf: (path) => changeOf(path, base, root),
    uses: once(() => importUses(files, packages)),
    sheets: once(() => new Map([...files].filter(([path]) => path.endsWith(".css")).map(([path, text]) => [path, cssParts(text)]))),
    frameDocs: once(() => frameDocs(root)),
  };
}

/**
 * The kit's hook: the light list since the last run, and the deep list since
 * the last deep run. With `trace`, also the targeted list and the untraced
 * files (screen-trace.mjs), for a targeted run, `wf screens scope`, and the
 * choice page; the kit passes false for the other runs and an accept.
 */
export function lists({ root, state, screens, trace = false }) {
  const files = readSources(root);
  const packages = readPackages(root);
  const graph = importGraph(files, packages);
  const reach = screenReach(screens, files, graph);
  const by = importers(graph);
  const light = changedLists(changedSince(state.last, root), reach, by).light;
  const changed = changedSince(state.deep, root);
  const sinceDeep = changedLists(changed, reach, by);
  const deep = new Map([...sinceDeep.deep, ...sinceDeep.light]);
  if (!trace) return { light, deep };
  return { light, deep, ...traceLists(changed, traceContext({ root, base: state.deep, files, packages, reach, by })) };
}
