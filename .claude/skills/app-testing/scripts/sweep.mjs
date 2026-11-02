#!/usr/bin/env node
// Screenshots of every scenario, for looking at the UI, not for testing it.
// It opens each scenario where its journey was left, in the default look and
// in a stress look, and lists only the pictures that changed since the last
// accepted run. Run from anywhere. See ../SKILL.md.
//
//   node sweep.mjs [--pass default|stress] [scenario ...]
//   node sweep.mjs --accept     the latest pictures become the accepted ones

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO = resolve(HERE, "../../../..");
const APP = join(HERE, "app.mjs");
const LATEST = join(REPO, ".cache/sweep/latest");
const ACCEPTED = join(REPO, ".cache/sweep/accepted");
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
const APP_SCREENS = [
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

function place() {
  const res = spawnSync("sqlite3", [APP_DB, "SELECT plugin_id || '|' || part FROM journey_place LIMIT 1"], {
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
  const steps = [`go ${shot.route ?? routeFor(place())}`];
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
  for (const passName of passNames) {
    const folder = join(LATEST, passName);
    mkdirSync(folder, { recursive: true });
    const pictures = [];
    for (const shot of shots) {
      const path = join(folder, `${shot.name}.png`);
      rmSync(path, { force: true });
      const problem = shoot({ ...shot, path }, PASSES[passName]);
      if (problem || !existsSync(path)) {
        failed.push(`${passName}/${shot.name}: ${problem}`);
        continue;
      }
      const kept = join(ACCEPTED, passName, `${shot.name}.png`);
      pictures.push({ name: shot.name, hash: hashOf(path), accepted: existsSync(kept) ? hashOf(kept) : null });
    }
    const { added, changed, same, repeats } = compare(pictures);
    console.log(`${passName}: ${pictures.length} pictures, ${same} unchanged, ${repeats} repeat another`);
    for (const name of [...changed, ...added]) console.log(`  ${join(folder, `${name}.png`)}`);
  }
  for (const line of failed) console.log(`FAILED ${line}`);
  app("stop");
  process.exit(failed.length === 0 ? 0 : 1);
}

function main() {
  const args = process.argv.slice(2);
  if (args.includes("--accept")) {
    mkdirSync(ACCEPTED, { recursive: true });
    cpSync(LATEST, ACCEPTED, { recursive: true });
    console.log(`Accepted the pictures in ${LATEST}.`);
    return;
  }
  sweep(args);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
