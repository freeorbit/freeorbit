#!/usr/bin/env node
// Screenshots for looking at the UI, not for testing it. It opens each named
// screen where its journey was left, in the default look and a stress look,
// and lists only the pictures that changed since the last accepted run. Run
// from anywhere. See ../SKILL.md.
//
//   node sweep.mjs [--pass default|stress] [screen ...]
//   node sweep.mjs --sheets     the changed pictures, six to a sheet
//   node sweep.mjs --places     record where each scenario opens
//   node sweep.mjs --accept     the latest pictures become the accepted ones

import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO = resolve(HERE, "../../../..");
const APP = join(HERE, "../../app-testing/scripts/app.mjs");
const SWEEP = join(REPO, ".cache/sweep");
const LATEST = join(SWEEP, "latest");
const ACCEPTED = join(SWEEP, "accepted");
const SHEETS = join(SWEEP, "sheets");
/** Where each scenario opens, and the commit last accepted, for scope.mjs. */
export const PLACES = join(SWEEP, "places.json");
export const ACCEPTED_AT = join(SWEEP, "accepted-at");
const CHANGED = join(SWEEP, "changed.json");
const ON_A_SHEET = 6;
const APP_DB = "/tmp/dealphabet-agent/data/app.dealphabet.desktop/app.sqlite";

/** The looks to sweep. Stress puts the choices most likely to break together. */
export const PASSES = {
  default: { size: null, look: null },
  stress: {
    size: "800x560",
    look: { appearance: "light", corners: "round", density: "compact", textSize: "large" },
  },
};

/** Screens no scenario's journey opens on, with the scenario to see them from. */
export const APP_SCREENS = [
  { name: "app-catalog", scenario: "gmail-fresh", route: "#/catalog" },
  { name: "app-settings", scenario: "gmail-fresh", route: "#/settings" },
];

/** Where a scenario was left, from its plugin and part. */
export function routeFor(place) {
  const [plugin, part] = place.trim().split("|");
  return plugin && part ? `#/plugins/${plugin}/${part}` : "#/catalog";
}

/** Sort pictures against the accepted ones. Each is { name, hash, accepted }. */
export function compare(pictures) {
  const firstWith = new Map();
  const result = { added: [], changed: [], same: 0, repeats: 0 };
  for (const { name, hash, accepted } of pictures) {
    if (accepted === hash) result.same += 1;
    else if (firstWith.has(hash)) result.repeats += 1;
    else if (accepted === null) result.added.push(name);
    else result.changed.push(name);
    if (!firstWith.has(hash)) firstWith.set(hash, name);
  }
  return result;
}

function app(...args) {
  const res = spawnSync("node", [APP, ...args], { encoding: "utf8" });
  return { ok: res.status === 0, out: `${res.stdout ?? ""}${res.stderr ?? ""}` };
}

function hashOf(path) {
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}

function scenarios() {
  const res = spawnSync("cargo", ["run", "--quiet", "-p", "dealphabet-testdata", "--", "list", "--tsv"], {
    cwd: REPO,
    encoding: "utf8",
  });
  if (res.status !== 0) throw new Error(res.stderr);
  return res.stdout
    .split("\n")
    .filter(Boolean)
    .map((line) => line.split("\t")[2]);
}

function place(db = APP_DB) {
  const res = spawnSync("sqlite3", [db, "SELECT plugin_id || '|' || part FROM journey_place LIMIT 1"], {
    encoding: "utf8",
  });
  return res.stdout ?? "";
}

/** Open one scenario on one screen and save its picture. */
function shoot(shot, pass) {
  const start = ["start", "--fresh", "--scenario", shot.scenario];
  if (pass.size) start.push("--size", pass.size);
  const started = app(...start);
  if (!started.ok) return started.out.trim().split("\n").pop();
  const left = place();
  shot.places[shot.name] = shot.route ?? left.trim();
  const steps = [`go ${shot.route ?? routeFor(left)}`];
  if (pass.look) {
    steps.push(`eval Object.assign(document.documentElement.dataset,${JSON.stringify(pass.look)}) && 1`);
  }
  steps.push(`shot ${shot.path}`);
  const shown = app("run", ...steps);
  return shown.ok ? null : shown.out.trim().split("\n").pop();
}

function sweep(args) {
  const at = args.indexOf("--pass");
  const passNames = at >= 0 ? [args[at + 1]] : Object.keys(PASSES);
  const named = args.filter((arg, index) => !arg.startsWith("--") && (at < 0 || index !== at + 1));
  const all = scenarios().map((name) => ({ name, scenario: name }));
  const every = [...all, ...APP_SCREENS];
  const shots = named.length > 0 ? every.filter((s) => named.includes(s.name)) : every;
  const failed = [];
  const places = existsSync(PLACES) ? JSON.parse(readFileSync(PLACES, "utf8")) : {};
  const toRead = [];
  for (const passName of passNames) {
    const folder = join(LATEST, passName);
    mkdirSync(folder, { recursive: true });
    const pictures = [];
    for (const shot of shots) {
      const path = join(folder, `${shot.name}.png`);
      rmSync(path, { force: true });
      const problem = shoot({ ...shot, path, places }, PASSES[passName]);
      if (problem || !existsSync(path)) {
        failed.push(`${passName}/${shot.name}: ${problem}`);
        continue;
      }
      const kept = join(ACCEPTED, passName, `${shot.name}.png`);
      pictures.push({ name: shot.name, hash: hashOf(path), accepted: existsSync(kept) ? hashOf(kept) : null });
    }
    const { added, changed, same, repeats } = compare(pictures);
    console.log(`${passName}: ${pictures.length} pictures, ${same} unchanged, ${repeats} repeat another`);
    for (const name of [...changed, ...added]) {
      toRead.push(join(folder, `${name}.png`));
      console.log(`  ${join(folder, `${name}.png`)}`);
    }
  }
  writeFileSync(PLACES, JSON.stringify(places, null, 1));
  writeFileSync(CHANGED, JSON.stringify(toRead));
  for (const line of failed) console.log(`FAILED ${line}`);
  app("stop");
  process.exit(failed.length === 0 ? 0 : 1);
}

/** Record where each scenario opens, with no app and no picture. */
function learnPlaces() {
  const places = Object.fromEntries(APP_SCREENS.map((screen) => [screen.name, screen.route]));
  const data = join(SWEEP, "places-data");
  for (const name of scenarios()) {
    rmSync(data, { recursive: true, force: true });
    const built = spawnSync("cargo", ["run", "--quiet", "-p", "dealphabet-testdata", "--", "scenario", name, "--data", data], {
      cwd: REPO,
      encoding: "utf8",
    });
    if (built.status === 0) places[name] = place(join(data, "app.sqlite")).trim();
    else console.log(`could not build ${name}`);
  }
  rmSync(data, { recursive: true, force: true });
  writeFileSync(PLACES, JSON.stringify(places, null, 1));
  console.log(`Recorded where ${Object.keys(places).length} screens open.`);
}

/** The changed pictures on contact sheets, so a first look costs less. */
function sheets() {
  const pictures = JSON.parse(readFileSync(CHANGED, "utf8"));
  rmSync(SHEETS, { recursive: true, force: true });
  mkdirSync(SHEETS, { recursive: true });
  for (let at = 0; at < pictures.length; at += ON_A_SHEET) {
    const out = join(SHEETS, `sheet-${at / ON_A_SHEET}.png`);
    const labelled = pictures
      .slice(at, at + ON_A_SHEET)
      .flatMap((path) => ["-label", path.split("/").slice(-2).join("/").replace(".png", ""), path]);
    const layout = ["-tile", "3x2", "-geometry", "660x+4+4", out];
    execFileSync("magick", ["montage", "-pointsize", "18", "-background", "#333", "-fill", "white", ...labelled, ...layout]);
    console.log(out);
  }
}

function accept() {
  mkdirSync(ACCEPTED, { recursive: true });
  cpSync(LATEST, ACCEPTED, { recursive: true });
  writeFileSync(ACCEPTED_AT, execFileSync("git", ["rev-parse", "HEAD"], { cwd: REPO, encoding: "utf8" }));
  console.log(`Accepted the pictures in ${LATEST}.`);
}

function main() {
  const args = process.argv.slice(2);
  if (args.includes("--accept")) return accept();
  if (args.includes("--sheets")) return sheets();
  if (args.includes("--places")) return learnPlaces();
  sweep(args);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
