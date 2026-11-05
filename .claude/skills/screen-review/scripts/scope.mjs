#!/usr/bin/env node
// Which screens a change reaches, from the files changed since the last
// accepted run. A code file reaches the screens that open on its page; a
// frame's HTML or PNG reaches that frame's screen; a shared file reaches them
// all. It reads the repo's folders and each screen's Reach, so it knows no
// feature. See ../SKILL.md.
//
//   node scope.mjs           the screens, why, and about how long a check takes
//   node scope.mjs --names   only the names, one a line, for screens.mjs

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { allScreens, parseReach, placeOf, REPO } from "./screenList.mjs";

const ACCEPTED_AT = join(REPO, ".cache/screens/accepted-at");
/** Two app starts a screen, at about three seconds each. */
const SECONDS_A_SCREEN = 6;
const SHARED = /^(packages\/ui-kit\/|apps\/desktop\/src\/(shell\/|[^/]+\.(tsx|css)$)|docs\/design\/frames\/shared\/)/;
const APP_ROUTE = /^apps\/desktop\/src\/routes\/([^/.]+)/;
const PLUGIN_PART = /^plugins\/([^/]+)\/ui\/src\/pages\/([^/]+)\//;
const PLUGIN_UI = /^plugins\/([^/]+)\/ui\/src\//;
const FRAME = /^docs\/design\/(?:frames\/[^/]+\/([^/]+)\.html|review\/[^/]+\/([^/]+)\.png)$/;
const NOT_UI = /\.test\.(ts|tsx|mjs)$/;

/** Each screen's name and where it opens, from its Reach. */
export function places(screens) {
  return Object.fromEntries(screens.map((screen) => [screen.name, placeOf(parseReach(screen.reach)) ?? ""]));
}

/** The screens a changed file reaches. Null means every screen. */
export function screensFor(path, where) {
  if (NOT_UI.test(path)) return [];
  if (SHARED.test(path)) return null;
  const names = Object.keys(where);
  const frame = path.match(FRAME);
  if (frame) return names.filter((name) => name === (frame[1] ?? frame[2]));
  const route = path.match(APP_ROUTE);
  if (route) {
    const wanted = `#/${route[1].toLowerCase()}`;
    return names.filter((name) => where[name].toLowerCase().startsWith(wanted));
  }
  const part = path.match(PLUGIN_PART);
  if (part) return names.filter((name) => where[name] === `${part[1]}|${part[2]}`);
  const plugin = path.match(PLUGIN_UI);
  if (plugin) return names.filter((name) => where[name].startsWith(`${plugin[1]}|`));
  return [];
}

/** The screens for this change, and why. */
export function suggest(changed, where) {
  const reach = new Set();
  const shared = [];
  for (const path of changed) {
    const screens = screensFor(path, where);
    if (screens === null) shared.push(path);
    else for (const name of screens) reach.add(name);
  }
  if (shared.length > 0) {
    return { screens: Object.keys(where), why: `Shared files can reach every screen: ${shared.join(", ")}.` };
  }
  const screens = [...reach].sort();
  if (screens.length === 0) return { screens, why: "No UI file or frame changed." };
  return { screens, why: `${screens.length} screens reached by what changed.` };
}

function git(...args) {
  return execFileSync("git", args, { cwd: REPO, encoding: "utf8" }).split("\n").filter(Boolean);
}

function main() {
  const base = existsSync(ACCEPTED_AT) ? readFileSync(ACCEPTED_AT, "utf8").trim() : "origin/main";
  const changed = [...git("diff", "--name-only", base), ...git("ls-files", "--others", "--exclude-standard")];
  const found = suggest(changed, places(allScreens()));
  if (process.argv.includes("--names")) {
    for (const name of found.screens) console.log(name);
    if (found.screens.length === 0) console.error(found.why);
    return;
  }
  console.log(`Since ${base.slice(0, 7)}. ${found.why}`);
  if (found.screens.length === 0) return;
  console.log(`About ${Math.round((found.screens.length * SECONDS_A_SCREEN) / 60)} minutes: ${found.screens.join(", ")}`);
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) main();
