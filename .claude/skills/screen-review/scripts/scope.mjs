#!/usr/bin/env node
// Which screens a change reaches, split into a light list and a deep list.
// See ../SKILL.md.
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
// no feature.
//
//   node scope.mjs           both lists since the last light and deep runs, and how long each takes
//   node scope.mjs --names light|deep   only the names, one a line, for screens.mjs

import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

import { allScreens, parseReach, placeOf, REPO } from "./screenList.mjs";
import { readState } from "./state.mjs";

/** One app start and its steps, at about three seconds. */
export const SECONDS_A_SHOT = 3;
const NOT_UI = /(\.test\.(ts|tsx|mjs)$|\/bindings\.ts$|\.d\.ts$)/;
/** Files that every screen shows, whatever imports them. */
const EVERY = /^(packages\/ui-kit\/src\/tokens\.css|apps\/desktop\/src\/[^/]+\.css|docs\/design\/frames\/shared\/)/;
/** The shell, mounted on every screen. Its imports reach every screen too. */
const SHELL = "apps/desktop/src/shell/Shell.tsx";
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
  for (const match of text.matchAll(/export\s+(type\s+)?\{([^}]*)\}\s*from\s*"([^"]+)"/g)) {
    if (match[1]) continue;
    const target = resolve(path, match[3], files, packages);
    if (!target) continue;
    for (const part of match[2].split(",")) {
      const name = part.trim().replace(/^type\s+/, "").split(/\s+as\s+/).pop();
      if (name && !part.trim().startsWith("type ")) named.set(name, target);
    }
  }
  for (const match of text.matchAll(/export\s+\*\s+from\s*"([^"]+)"/g)) {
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
    else for (const target of star) for (const file of behind(target, [name], files, packages, new Set(seen))) out.add(file);
  }
  return [...out];
}

/** What each file imports, as the files that hold what it uses. Type-only imports are left out. */
export function importGraph(files, packages) {
  const graph = new Map();
  for (const [path, text] of files) {
    const deps = new Set();
    for (const match of text.matchAll(/import\s+(type\s+)?([\s\S]*?)\s+from\s*"([^"]+)"/g)) {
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
    for (const match of text.matchAll(/import\s+"([^"]+)"/g)) {
      const target = resolve(path, match[1], files, packages);
      if (target) deps.add(target);
    }
    graph.set(path, deps);
  }
  return graph;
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

/** The files a place opens on: a plugin part's folder, a plugin's overview, or an app route's files. */
export function entriesOf(place, files) {
  if (!place) return [];
  const [plugin, part] = place.split("|");
  if (part === "overview") return [`plugins/${plugin}/ui/src/pages/Overview.tsx`].filter((path) => files.has(path));
  if (part) return [...files.keys()].filter((path) => path.startsWith(`plugins/${plugin}/ui/src/pages/${part}/`));
  const route = place.match(/^#\/([^/?]+)/)?.[1]?.toLowerCase();
  if (!route) return [];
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
    return { name: screen.name, place, files: closure(entriesOf(place, files), graph), shell };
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
export function reachOfFile(path, reach, by = new Map(), seen = new Set(), top = true) {
  if (NOT_UI.test(path)) return null;
  const found = directReach(path, reach);
  if (found || seen.has(path)) return found;
  seen.add(path);
  const names = new Set();
  let deep = false;
  for (const parent of by.get(path) ?? []) {
    const up = reachOfFile(parent, reach, by, seen, false);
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
  let hit = reach.filter((screen) => screen.files.has(path));
  const plugin = path.match(PLUGIN_UI);
  // A plugin file no page imports, such as its entry, reaches that plugin's screens.
  if (hit.length === 0 && plugin) hit = reach.filter((screen) => screen.place.startsWith(`${plugin[1]}|`));
  if (hit.length === 0) return null;
  const places = new Set(hit.map((screen) => screen.place));
  return { kind: places.size > 1 ? "deep" : "light", names: hit.map((screen) => screen.name) };
}

/** The light and deep lists for these changed files, with the files that put each screen there. */
export function lists(changed, reach, by = new Map()) {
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

function git(...args) {
  return execFileSync("git", args, { cwd: REPO, encoding: "utf8" }).split("\n").filter(Boolean);
}

/** Files changed since a commit, plus uncommitted and untracked ones. */
export function changedSince(base) {
  return [...new Set([...git("diff", "--name-only", base), ...git("ls-files", "--others", "--exclude-standard")])];
}

/** The light list since the last run, and the deep list since the last deep run. */
export function currentLists() {
  const state = readState();
  const files = readSources();
  const graph = importGraph(files, readPackages());
  const reach = screenReach(allScreens(), files, graph);
  const by = importers(graph);
  const light = lists(changedSince(state.last), reach, by).light;
  const sinceDeep = lists(changedSince(state.deep), reach, by);
  const deep = new Map([...sinceDeep.deep, ...sinceDeep.light]);
  return { state, light, deep };
}

function main() {
  const { state, light, deep } = currentLists();
  const at = process.argv.indexOf("--names");
  if (at >= 0) {
    const list = process.argv[at + 1] === "deep" ? deep : light;
    for (const name of [...list.keys()].sort()) console.log(name);
    return;
  }
  const minutes = (list, shots) => (list.size ? Math.max(1, Math.round((list.size * shots * SECONDS_A_SHOT) / 60)) : 0);
  console.log(`Light, since ${state.last.slice(0, 7)}: ${light.size} screens, about ${minutes(light, 1)} min for Default.`);
  for (const [name, why] of [...light].sort()) console.log(`  ${name}  (${why.join(", ")})`);
  console.log(`Deep, since ${state.deep.slice(0, 7)}: ${deep.size} screens, about ${minutes(deep, 4)} min for Default, Narrow, and Stress.`);
  const shared = [...new Set([...deep.values()].flat())].filter((path) => ![...light.values()].flat().includes(path));
  if (shared.length) console.log(`  reached through: ${shared.join(", ")}`);
  if (state.lightRuns.length) console.log(`Light runs waiting: ${state.lightRuns.join("; ")}`);
  if (state.deferred.count) console.log(`Deferred: ${state.deferred.count} times, last at ${state.deferred.at}`);
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) main();
