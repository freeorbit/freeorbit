#!/usr/bin/env node
// What a screen review should cover, from the files changed since the last
// accepted run. It reads the repo's folders and each scenario's journey place,
// so it knows no feature. It reports facts and a suggestion for the skill to
// put to the person. See ../SKILL.md.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { ACCEPTED_AT, APP_SCREENS, PASSES, PLACES } from "./sweep.mjs";

const REPO = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
/** Measured on the full sweep: 295 seconds for 112 pictures. */
const SECONDS_A_PICTURE = 2.6;
const SHARED = /^(packages\/ui-kit\/|apps\/desktop\/src\/(shell\/|[^/]+\.(tsx|css)$)|docs\/design\/frames\/shared\/)/;
const APP_ROUTE = /^apps\/desktop\/src\/routes\/([^/]+)/;
const PLUGIN_PART = /^plugins\/([^/]+)\/ui\/src\/pages\/([^/]+)\//;
const PLUGIN_UI = /^plugins\/([^/]+)\/ui\/src\//;
const NOT_UI = /\.test\.(ts|tsx|mjs)$/;

const isUi = (path) =>
  (SHARED.test(path) || APP_ROUTE.test(path) || PLUGIN_UI.test(path)) && !NOT_UI.test(path);

/** The app screen a file under routes/ belongs to, by the route's name. */
function appScreen(folder) {
  const name = folder.replace(/\.[a-z.]+$/, "").toLowerCase();
  return APP_SCREENS.find((screen) => name.startsWith(screen.route.slice(2)));
}

/** The screens each changed file can reach. Null means every screen. */
export function screensFor(path, places) {
  if (SHARED.test(path)) return null;
  const names = Object.keys(places);
  const route = path.match(APP_ROUTE);
  if (route) {
    const screen = appScreen(route[1]) ?? APP_SCREENS[0];
    return names.filter((name) => places[name] === screen.route);
  }
  const part = path.match(PLUGIN_PART);
  if (part) return names.filter((name) => places[name] === `${part[1]}|${part[2]}`);
  const plugin = path.match(PLUGIN_UI);
  return names.filter((name) => places[name].startsWith(`${plugin[1]}|`));
}

/** Which look to suggest, and why. */
export function suggestPass(changed, added) {
  if (added.some(isUi)) return { pass: "both", lookWhy: "new UI files can bring new screens" };
  if (changed.filter(isUi).some((path) => path.endsWith(".css"))) {
    return { pass: "stress", lookWhy: "styles changed, and those faults show most in the stress look" };
  }
  return { pass: "default", lookWhy: "no styles or new files, so the look a new user sees is enough" };
}

/** The suggestion for this change. `places` is null before any sweep. */
export function suggest(changed, added, places) {
  const ui = changed.filter(isUi);
  if (ui.length === 0) return { ask: false, why: "No UI file changed.", screens: [] };
  const all = places ? Object.keys(places) : [];
  if (!places || all.length === 0) {
    return { ask: true, full: true, why: "No record of where screens open yet. Run sweep.mjs --places first.", screens: [], ...suggestPass(changed, added) };
  }
  const reach = new Set();
  const shared = [];
  for (const path of ui) {
    const screens = screensFor(path, places);
    if (screens === null) shared.push(path);
    else for (const name of screens) reach.add(name);
  }
  const look = suggestPass(changed, added);
  if (shared.length > 0) {
    return { ask: true, full: true, why: `Shared files can reach every screen: ${shared.join(", ")}.`, screens: all, ...look };
  }
  const screens = [...reach].sort();
  if (screens.length === 0) {
    return { ask: false, why: `No scenario opens on what changed: ${ui.join(", ")}. Look at it with app-testing.`, screens };
  }
  return { ask: true, full: false, why: `${ui.length} UI files changed: ${ui.join(", ")}.`, screens, ...look };
}

function git(...args) {
  return execFileSync("git", args, { cwd: REPO, encoding: "utf8" }).split("\n").filter(Boolean);
}

function main() {
  const base = existsSync(ACCEPTED_AT) ? readFileSync(ACCEPTED_AT, "utf8").trim() : "HEAD~1";
  const tracked = git("diff", "--name-only", base);
  const untracked = git("ls-files", "--others", "--exclude-standard");
  const newFiles = [...git("diff", "--name-only", "--diff-filter=A", base), ...untracked];
  const places = existsSync(PLACES) ? JSON.parse(readFileSync(PLACES, "utf8")) : null;
  const found = suggest([...tracked, ...untracked], newFiles, places);
  if (!found.ask) return console.log(found.why);
  const count = found.full ? Object.keys(places ?? {}).length || 56 : found.screens.length;
  const seconds = (pass) => Math.round(count * SECONDS_A_PICTURE * (pass === "both" ? Object.keys(PASSES).length : 1));
  console.log(`Since ${base.slice(0, 7)}. ${found.why}`);
  console.log(`Scope: ${found.full ? `every screen, ${count}` : `${count} screens: ${found.screens.join(", ")}`}`);
  console.log(`Suggested look: ${found.pass}, because ${found.lookWhy}.`);
  for (const pass of ["default", "stress", "both"]) console.log(`  ${pass}: about ${seconds(pass)} seconds`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
