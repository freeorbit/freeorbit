#!/usr/bin/env node
// The one screen check. A run is light, deep, or deferred, and takes the
// pictures ticked for it. See ../SKILL.md.
//
//   --wide    Default: 1280x800, the viewport, beside its frame
//   --narrow  800x560, the whole page, scrolled and joined
//   --stress  also each ticked viewport in the stress look: light, round
//             corners, compact, large text
//
// Each ticked viewport is shot as a new install shows it, and in the stress
// look too when it is ticked. A screen is listed to read
// when one of its pictures or its frame changed since the last accept, or it
// is new. The frames in scope are rendered from their HTML first, so a pair
// never shows a stale frame.
//
//   node screens.mjs --light [pictures]   the light list (default: --wide)
//   node screens.mjs --deep [pictures]    the light and deep lists (default: --wide --narrow --stress)
//   node screens.mjs --defer              count a deferred chunk end; nothing is shot
//   node screens.mjs <screen> ...         these screens (default: wide default, narrow stress)
//   node screens.mjs --chunk 30 | --all   the chunk's screens, or every screen
//   node screens.mjs --sheets             the listed pictures, six to a sheet
//   node screens.mjs --accept             the run's pictures become the accepted ones; a light
//                                         or deep run also moves the state
//   node screens.mjs --check              the list covers every frame and scenario (no app; in pnpm check)
//
// pictures: --wide --narrow --stress

import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { currentLists } from "./scope.mjs";
import { allScreens, chunkStories, coverage, parseReach, REPO } from "./screenList.mjs";
import { afterDefer, afterRun, headCommit, readState, writeState } from "./state.mjs";

const APP = join(REPO, ".claude/skills/app-testing/scripts/app.mjs");
const OUT = join(REPO, ".cache/screens");
const LATEST = join(OUT, "latest");
const ACCEPTED = join(OUT, "accepted.json");
const RUN = join(LATEST, "run.json");
const TO_READ = join(OUT, "to-read.json");
const REVIEW = join(REPO, "docs/design/review");
const ON_A_SHEET = 6;

/** The stress look: the choices most likely to break, together. */
export const STRESS = { appearance: "light", corners: "round", density: "compact", textSize: "large" };

const SIZES = ["wide", "narrow"];

/**
 * The pictures a run takes, such as "wide-default": each ticked viewport as a
 * new install shows it, and in the stress look too when --stress is ticked.
 * With no viewport ticked, a light run takes wide, a deep run both with the
 * stress look, and a named run wide and the stress look narrow.
 */
export function shotsFor(args, mode) {
  const sizes = SIZES.filter((size) => args.includes(`--${size}`));
  const stress = args.includes("--stress");
  if (sizes.length === 0) {
    if (stress) throw new Error("--stress needs a viewport: --wide, --narrow, or both");
    if (mode === "light") return ["wide-default"];
    if (mode === "deep") return ["wide-default", "wide-stress", "narrow-default", "narrow-stress"];
    return ["wide-default", "narrow-stress"];
  }
  return sizes.flatMap((size) => (stress ? [`${size}-default`, `${size}-stress`] : [`${size}-default`]));
}

/**
 * Why a screen must be read again, from its hashes now and when accepted:
 * "new", "app changed", "frame changed", "both", or null when nothing did.
 * Only the pictures taken now count; one never taken before makes it new.
 */
export function why(now, kept) {
  if (!kept) return "new";
  const shots = Object.keys(now).filter((key) => key !== "frame");
  if (shots.some((key) => !(key in kept))) return "new";
  const app = shots.some((key) => now[key] !== kept[key]);
  const frame = (now.frame ?? null) !== (kept.frame ?? null);
  if (app && frame) return "both";
  if (app) return "app changed";
  if (frame) return "frame changed";
  return null;
}

/** The accepted hashes. Older ones named the two pictures wide and narrow. */
export function migrate(kept) {
  return Object.fromEntries(
    Object.entries(kept).map(([name, hashes]) => {
      const { wide, narrow, ...rest } = hashes;
      return [name, { ...(wide ? { "wide-default": wide } : {}), ...(narrow ? { "narrow-stress": narrow } : {}), ...rest }];
    }),
  );
}

function readAccepted() {
  return existsSync(ACCEPTED) ? migrate(JSON.parse(readFileSync(ACCEPTED, "utf8"))) : {};
}

function app(...args) {
  const res = spawnSync("node", [APP, ...args], { cwd: REPO, encoding: "utf8" });
  return { ok: res.status === 0, out: `${res.stdout ?? ""}${res.stderr ?? ""}` };
}

function hashOf(path) {
  return existsSync(path) ? createHash("sha256").update(readFileSync(path)).digest("hex") : null;
}

/** Scenario names, from the test-data tool itself. */
export function scenarioNames() {
  const res = spawnSync("cargo", ["run", "--quiet", "-p", "freeorbit-testdata", "--", "list", "--tsv"], {
    cwd: REPO,
    encoding: "utf8",
  });
  if (res.status !== 0) throw new Error(res.stderr);
  return res.stdout.split("\n").filter(Boolean).map((line) => line.split("\t")[2]);
}

/** The rendered PNG for a framed screen, by its name. */
function framePicture(name) {
  for (const area of readdirSync(REVIEW)) {
    const path = join(REVIEW, area, `${name}.png`);
    if (existsSync(path)) return path;
  }
  return null;
}

/** Start the app on the scenario at a size, walk the steps, and save the last picture. */
function shoot(reach, size, look, last, out) {
  app("stop");
  const start = ["start", "--fresh", "--scenario", reach.scenario];
  if (size) start.push("--size", size);
  const started = app(...start);
  if (!started.ok) return `could not start: ${started.out.trim().split("\n").pop()}`;
  const steps = [...reach.steps];
  // The look goes on after the first step, once the page that the steps start from is open.
  if (look) steps.splice(1, 0, `eval Object.assign(document.documentElement.dataset,${JSON.stringify(look)}) && 1`);
  const ran = app("run", ...steps, `${last} ${out}`);
  if (!ran.ok) {
    const lines = ran.out.trim().split("\n");
    return `a step failed: ${lines.find((line) => line.startsWith("FAIL")) ?? lines.pop()}`;
  }
  return null;
}

/** The screens to check, from the arguments. */
function pick(args, screens) {
  for (const mode of ["light", "deep"]) {
    if (!args.includes(`--${mode}`)) continue;
    const { light, deep } = currentLists();
    const names = new Set(mode === "light" ? light.keys() : [...light.keys(), ...deep.keys()]);
    return screens.filter((screen) => names.has(screen.name));
  }
  if (args.includes("--all")) return screens;
  const at = args.indexOf("--chunk");
  if (at >= 0) {
    const texts = ["docs/log/build-order.md", "docs/log/chunks-done.md"]
      .map((file) => join(REPO, file))
      .filter((file) => existsSync(file))
      .map((file) => readFileSync(file, "utf8"));
    const stories = chunkStories(args[at + 1], texts);
    if (!stories) throw new Error(`no chunk ${args[at + 1]} in the build order or the done list`);
    return screens.filter((screen) => screen.stories.some((story) => stories.includes(story)));
  }
  const names = args.filter((arg) => !arg.startsWith("--"));
  if (names.length > 0) {
    const unknown = names.filter((name) => !screens.some((screen) => screen.name === name));
    if (unknown.length) throw new Error(`no screen called ${unknown.join(", ")} in any screens.md`);
    return screens.filter((screen) => names.includes(screen.name));
  }
  return null;
}

function run(args) {
  const screens = allScreens();
  const mode = args.includes("--deep") ? "deep" : args.includes("--light") ? "light" : null;
  const picked = pick(args, screens);
  if (!picked) throw new Error("say --light, --deep, --defer, --chunk N, --all, or screen names; node scope.mjs shows both lists");
  const shots = shotsFor(args, mode);

  // Render the frames in scope, so a pair never shows a stale frame.
  const framed = picked.filter((screen) => screen.framed && parseReach(screen.reach)).map((screen) => screen.name);
  if (framed.length) {
    const rendered = spawnSync("python3", [join(REPO, "tools/design/render.py"), ...framed], { cwd: REPO, encoding: "utf8" });
    if (rendered.status !== 0) console.log(`FAILED render: ${rendered.stdout}${rendered.stderr}`.trim());
  }

  const accepted = readAccepted();
  // Only this run's screens can be accepted, so an accept covers only what was read.
  // Other screens' pictures stay, so a small rerun does not lose a big run's.
  const latest = {};
  mkdirSync(LATEST, { recursive: true });
  const toRead = [];
  const failed = [];
  const notReached = [];
  for (const screen of picked) {
    const reach = parseReach(screen.reach);
    if (!reach) {
      notReached.push(`${screen.name} (${screen.reach})`);
      continue;
    }
    const paths = Object.fromEntries(shots.map((shot) => [shot, join(LATEST, `${screen.name}-${shot}.png`)]));
    for (const old of [...Object.values(paths), join(LATEST, `${screen.name}-pair.png`)]) rmSync(old, { force: true });
    let problem = null;
    for (const shot of shots) {
      const [size, look] = shot.split("-");
      problem = shoot(reach, size === "narrow" ? "800x560" : null, look === "stress" ? STRESS : null, size === "narrow" ? "page" : "shot", paths[shot]);
      if (problem) break;
    }
    if (problem) {
      failed.push(`${screen.name}: ${problem}`);
      continue;
    }
    const frame = screen.framed ? framePicture(screen.name) : null;
    const now = { ...Object.fromEntries(shots.map((shot) => [shot, hashOf(paths[shot])])), frame: hashOf(frame ?? "") };
    latest[screen.name] = now;
    const reason = why(now, accepted[screen.name]);
    if (!reason) continue;
    // The default wide picture sits beside its frame, which is drawn in the default look.
    const pictures = shots.map((shot) => {
      if (shot !== "wide-default" || !frame) return paths[shot];
      const pair = join(LATEST, `${screen.name}-pair.png`);
      execFileSync("magick", [frame, paths[shot], "+append", pair]);
      return pair;
    });
    toRead.push({ name: screen.name, why: reason, pictures, framed: Boolean(frame) });
  }
  app("stop");
  writeFileSync(join(LATEST, "hashes.json"), JSON.stringify(latest, null, 1));
  writeFileSync(TO_READ, JSON.stringify(toRead, null, 1));
  writeFileSync(RUN, JSON.stringify({ mode, shots, failed: failed.length }, null, 1));

  console.log(`${picked.length} screens: ${toRead.length} to read, ${picked.length - toRead.length - failed.length - notReached.length} unchanged.`);
  for (const item of toRead) {
    console.log(`  ${item.name} (${item.why}${item.framed ? "" : ", no frame"})`);
    for (const path of item.pictures) console.log(`    ${path}`);
  }
  for (const line of notReached) console.log(`not reached: ${line}`);
  for (const line of failed) console.log(`FAILED ${line}`);
  if (failed.length) process.exitCode = 1;
}

/** The listed pictures on contact sheets, for a first look that costs less. */
function sheets() {
  const items = existsSync(TO_READ) ? JSON.parse(readFileSync(TO_READ, "utf8")) : [];
  const dir = join(OUT, "sheets");
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const pictures = items.flatMap((item) =>
    item.pictures.map((path) => [path, `${item.name} ${path.split(`${item.name}-`).pop().replace(".png", "")}`]),
  );
  for (let at = 0; at < pictures.length; at += ON_A_SHEET) {
    const out = join(dir, `sheet-${at / ON_A_SHEET}.png`);
    const labelled = pictures.slice(at, at + ON_A_SHEET).flatMap(([path, label]) => ["-label", label, path]);
    execFileSync("magick", ["montage", "-pointsize", "18", "-background", "#333", "-fill", "white", ...labelled, "-tile", "2x3", "-geometry", "900x+4+4", out]);
    console.log(out);
  }
}

/**
 * The latest hashes become the accepted ones. Only screens shot in this run
 * move, and only their pictures taken this run. A light or deep run also moves
 * the state, unless a screen failed to shoot.
 */
function accept() {
  const latest = existsSync(join(LATEST, "hashes.json")) ? JSON.parse(readFileSync(join(LATEST, "hashes.json"), "utf8")) : {};
  const accepted = readAccepted();
  for (const [name, hashes] of Object.entries(latest)) accepted[name] = { ...accepted[name], ...hashes };
  writeFileSync(ACCEPTED, JSON.stringify(accepted, null, 1));
  rmSync(TO_READ, { force: true });
  const run = existsSync(RUN) ? JSON.parse(readFileSync(RUN, "utf8")) : {};
  console.log(`Accepted ${Object.keys(latest).length} screens.`);
  if (!run.mode) return;
  if (run.failed) {
    console.log(`The ${run.mode} run had ${run.failed} screens that did not shoot, so the state does not move. Fix them and run again.`);
    return;
  }
  const state = afterRun(readState(), run.mode, headCommit());
  writeState(state);
  rmSync(RUN, { force: true });
  console.log(`The ${run.mode} run is recorded at ${state.last.slice(0, 7)}.`);
}

/** A chunk end deferred the review: count it, and shoot nothing. */
function defer() {
  const state = afterDefer(readState(), headCommit());
  writeState(state);
  console.log(`Deferred ${state.deferred.count} times, last at ${state.deferred.at}. The lists keep growing until a run.`);
}

/** The list covers every frame row and every scenario. No app, so it runs in pnpm check. */
function check() {
  const problems = coverage(allScreens(), scenarioNames());
  for (const line of problems) console.log(line);
  if (problems.length) {
    console.log(`${problems.length} to fix. See .claude/skills/screen-review/SKILL.md, "The screen list".`);
    process.exitCode = 1;
  } else console.log("Every frame and scenario is on the screen list.");
}

function main() {
  const args = process.argv.slice(2);
  if (args.includes("--check")) return check();
  if (args.includes("--accept")) return accept();
  if (args.includes("--defer")) return defer();
  if (args.includes("--sheets")) return sheets();
  run(args);
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  try {
    main();
  } catch (err) {
    console.error(err.message);
    process.exit(1);
  }
}
