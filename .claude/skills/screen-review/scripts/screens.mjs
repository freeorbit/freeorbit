#!/usr/bin/env node
// The one screen check. Each screen in the screens.md files gets two pictures:
//
//   wide    1280x800, the default look, beside its frame when it has one
//   narrow  800x560, the stress look (light, round, compact, large text),
//           the whole page, scrolled and joined
//
// A screen is listed to read when its app pictures or its frame changed since
// the last accept, or it is new. The frames in scope are rendered from their
// HTML first, so a pair never shows a stale frame. See ../SKILL.md.
//
//   node screens.mjs                  the screens the changes since the last accept reach
//   node screens.mjs --chunk 30       the screens of the chunk's stories
//   node screens.mjs --all            every screen
//   node screens.mjs <screen> ...     these screens
//   node screens.mjs --sheets         the listed pictures, six to a sheet
//   node screens.mjs --accept         the latest pictures and frames become the accepted ones
//   node screens.mjs --check          the list covers every frame and scenario (no app; in pnpm check)

import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { allScreens, chunkStories, coverage, parseReach, REPO } from "./screenList.mjs";

const APP = join(REPO, ".claude/skills/app-testing/scripts/app.mjs");
const OUT = join(REPO, ".cache/screens");
const LATEST = join(OUT, "latest");
const ACCEPTED = join(OUT, "accepted.json");
export const ACCEPTED_AT = join(OUT, "accepted-at");
const TO_READ = join(OUT, "to-read.json");
const REVIEW = join(REPO, "docs/design/review");
const ON_A_SHEET = 6;

/** The narrow picture's look: the choices most likely to break, together. */
export const STRESS = { appearance: "light", corners: "round", density: "compact", textSize: "large" };

/**
 * Why a screen must be read again, from its hashes now and when accepted:
 * "new", "app changed", "frame changed", "both", or null when nothing did.
 */
export function why(now, kept) {
  if (!kept) return "new";
  const app = now.wide !== kept.wide || now.narrow !== kept.narrow;
  const frame = (now.frame ?? null) !== (kept.frame ?? null);
  if (app && frame) return "both";
  if (app) return "app changed";
  if (frame) return "frame changed";
  return null;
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
  let picked = pick(args, screens);
  if (!picked) {
    const res = spawnSync("node", [join(REPO, ".claude/skills/screen-review/scripts/scope.mjs"), "--names"], { cwd: REPO, encoding: "utf8" });
    const names = res.stdout.split("\n").filter(Boolean);
    if (names.length === 0) {
      console.log(res.stderr.trim() || "No screen is reached by what changed.");
      return;
    }
    picked = screens.filter((screen) => names.includes(screen.name));
  }

  // Render the frames in scope, so a pair never shows a stale frame.
  const framed = picked.filter((screen) => screen.framed && parseReach(screen.reach)).map((screen) => screen.name);
  if (framed.length) {
    const rendered = spawnSync("python3", [join(REPO, "tools/design/render.py"), ...framed], { cwd: REPO, encoding: "utf8" });
    if (rendered.status !== 0) console.log(`FAILED render: ${rendered.stdout}${rendered.stderr}`.trim());
  }

  const accepted = existsSync(ACCEPTED) ? JSON.parse(readFileSync(ACCEPTED, "utf8")) : {};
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
    const wide = join(LATEST, `${screen.name}-wide.png`);
    const narrow = join(LATEST, `${screen.name}-narrow.png`);
    for (const old of [wide, narrow, join(LATEST, `${screen.name}-pair.png`)]) rmSync(old, { force: true });
    const problem = shoot(reach, null, null, "shot", wide) ?? shoot(reach, "800x560", STRESS, "page", narrow);
    if (problem) {
      failed.push(`${screen.name}: ${problem}`);
      continue;
    }
    const frame = screen.framed ? framePicture(screen.name) : null;
    const now = { wide: hashOf(wide), narrow: hashOf(narrow), frame: hashOf(frame ?? "") };
    latest[screen.name] = now;
    const reason = why(now, accepted[screen.name]);
    if (!reason) continue;
    let widePath = wide;
    if (frame) {
      widePath = join(LATEST, `${screen.name}-pair.png`);
      execFileSync("magick", [frame, wide, "+append", widePath]);
    }
    toRead.push({ name: screen.name, why: reason, wide: widePath, narrow, framed: Boolean(frame) });
  }
  app("stop");
  writeFileSync(join(LATEST, "hashes.json"), JSON.stringify(latest, null, 1));
  writeFileSync(TO_READ, JSON.stringify(toRead, null, 1));

  console.log(`${picked.length} screens: ${toRead.length} to read, ${picked.length - toRead.length - failed.length - notReached.length} unchanged.`);
  for (const item of toRead) {
    console.log(`  ${item.name} (${item.why}${item.framed ? "" : ", no frame"})\n    ${item.wide}\n    ${item.narrow}`);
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
  const pictures = items.flatMap((item) => [
    [item.wide, `${item.name} wide`],
    [item.narrow, `${item.name} narrow`],
  ]);
  for (let at = 0; at < pictures.length; at += ON_A_SHEET) {
    const out = join(dir, `sheet-${at / ON_A_SHEET}.png`);
    const labelled = pictures.slice(at, at + ON_A_SHEET).flatMap(([path, label]) => ["-label", label, path]);
    execFileSync("magick", ["montage", "-pointsize", "18", "-background", "#333", "-fill", "white", ...labelled, "-tile", "2x3", "-geometry", "900x+4+4", out]);
    console.log(out);
  }
}

/** The latest hashes become the accepted ones. Only screens shot in this run move. */
function accept() {
  const latest = existsSync(join(LATEST, "hashes.json")) ? JSON.parse(readFileSync(join(LATEST, "hashes.json"), "utf8")) : {};
  const accepted = existsSync(ACCEPTED) ? JSON.parse(readFileSync(ACCEPTED, "utf8")) : {};
  writeFileSync(ACCEPTED, JSON.stringify({ ...accepted, ...latest }, null, 1));
  writeFileSync(ACCEPTED_AT, execFileSync("git", ["rev-parse", "HEAD"], { cwd: REPO, encoding: "utf8" }));
  rmSync(TO_READ, { force: true });
  console.log(`Accepted ${Object.keys(latest).length} screens.`);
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
