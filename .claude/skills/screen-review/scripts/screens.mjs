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
//   node screens.mjs --check              the list covers every frame and scenario, and each
//                                         unreached frame names an open chunk (no app; in pnpm check)
//   node screens.mjs --gate 35i           chunk end: the chunk's frames are reached or wait on a later chunk
//
// pictures: --wide --narrow --stress
//
//   --force    run --light or --deep before the code review has run or been
//              deferred at this commit; a chunk end waits for it otherwise
//
//   --jobs N   shoot on N apps at once, each on its own virtual display
//              (kwin_wayland --virtual), off the user's screen. The default is
//              one a core, up to 8. --jobs 1 shoots on the user's screen.

import { execFileSync, spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { designPaths, findFrame } from "freeorbit-workflow/lib/design/frames.mjs";
import { currentLists } from "./scope.mjs";
import { allScreens, chunkStories, coverage, gateProblems, parseReach, reachCounts, reachLine, REPO } from "./screenList.mjs";
import { afterDefer, afterRun, headCommit, readState, writeState } from "./state.mjs";

// The kit's app driver, `wf app`, run by its path so no shell or npx sits between.
const WF = join(REPO, "node_modules/freeorbit-workflow/bin/wf.mjs");
const OUT = join(REPO, ".cache/screens");
const LATEST = join(OUT, "latest");
const ACCEPTED = join(OUT, "accepted.json");
const RUN = join(LATEST, "run.json");
const TO_READ = join(OUT, "to-read.json");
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

let instance = 0;

function app(...args) {
  const env = { ...process.env, FREEORBIT_AGENT_INSTANCE: String(instance) };
  const res = spawnSync("node", [WF, "app", ...args], { cwd: REPO, encoding: "utf8", env });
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
  const frame = findFrame(name, designPaths(REPO));
  return frame && existsSync(frame.png) ? frame.png : null;
}

/** The steps that put a look on the open page. */
export function lookStep(look) {
  return `eval Object.assign(document.documentElement.dataset,${JSON.stringify(look)}) && 1`;
}

/**
 * One session's steps: walk the Reach once, take the default picture, then put
 * the stress look on the same page and take it again. A look is drawing only,
 * so the page needs no second walk (pictures matched the old way, 2026-11-09).
 */
export function sessionSteps(reach, looks, last, outs) {
  const steps = [...reach.steps];
  looks.forEach((look, at) => {
    // The look's colors and corners ease in, so the picture waits for them to finish.
    if (look) steps.push(lookStep(look), "wait 300");
    steps.push(`${last} ${outs[at]}`);
  });
  return steps;
}

/**
 * Start the app on the scenario at a size, walk the steps once, and save a
 * picture for each look. The app restarts on each start, but Vite stays up for
 * the run, and the scenario is built once into the run's cache.
 */
function shoot(reach, size, looks, last, outs, cache) {
  const start = ["start", "--fresh", "--scenario", reach.scenario, "--cache", cache];
  if (size) start.push("--size", size);
  const started = app(...start);
  if (!started.ok) return `could not start: ${started.out.trim().split("\n").pop()}`;
  const ran = app("run", ...sessionSteps(reach, looks, last, outs));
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
  const names = args.filter((arg, at) => !arg.startsWith("--") && args[at - 1] !== "--jobs");
  if (names.length > 0) {
    const unknown = names.filter((name) => !screens.some((screen) => screen.name === name));
    if (unknown.length) throw new Error(`no screen called ${unknown.join(", ")} in any screens.md`);
    return screens.filter((screen) => names.includes(screen.name));
  }
  return null;
}

/** Where a screen's pictures go in this run. */
function picturePaths(name, shots) {
  return Object.fromEntries(shots.map((shot) => [shot, join(LATEST, `${name}-${shot}.png`)]));
}

/** Shoot one screen's pictures, one session per size. The problem, or null. */
function shootScreen(screen, shots, cache) {
  const reach = parseReach(screen.reach);
  const paths = picturePaths(screen.name, shots);
  for (const old of [...Object.values(paths), join(LATEST, `${screen.name}-pair.png`)]) rmSync(old, { force: true });
  for (const size of SIZES) {
    const mine = shots.filter((shot) => shot.startsWith(`${size}-`));
    if (mine.length === 0) continue;
    const looks = mine.map((shot) => (shot.endsWith("-stress") ? STRESS : null));
    const problem = shoot(reach, size === "narrow" ? "800x560" : null, looks, size === "narrow" ? "page" : "shot", mine.map((shot) => paths[shot]), cache);
    if (problem) return problem;
  }
  return null;
}

/** Whether kwin_wayland is on the PATH, for the virtual displays. */
function kwinFound() {
  return spawnSync("sh", ["-c", "command -v kwin_wayland"]).status === 0;
}

/**
 * --jobs N, the apps that shoot at once, each on its own virtual display.
 * Without it, one app a core up to 8, which measured fastest on 8 cores
 * (2026-11-09: 8 and 10 tied), or 1 on the user's screen when kwin_wayland is
 * missing. --jobs 1 shoots on the user's screen, to watch.
 */
export function jobsOf(args, cores = availableParallelism(), hasKwin = kwinFound()) {
  const at = args.indexOf("--jobs");
  if (at < 0) return hasKwin ? Math.max(1, Math.min(8, cores)) : 1;
  const jobs = Number(args[at + 1]);
  if (!Number.isInteger(jobs) || jobs < 1 || jobs > 16) throw new Error("usage: --jobs N, from 1 to 16");
  return jobs;
}

/**
 * The screens split into N lists of about the same length, for N apps. The
 * list is cut in order of scenario, so screens on one scenario stay together
 * and each app builds a scenario at most once in its own cache.
 */
export function splitScreens(screens, jobs) {
  const sorted = [...screens].sort((a, b) => parseReach(a.reach).scenario.localeCompare(parseReach(b.reach).scenario));
  const size = Math.ceil(sorted.length / jobs);
  const lists = [];
  for (let at = 0; at < sorted.length; at += size) lists.push(sorted.slice(at, at + size));
  return lists;
}

/**
 * A virtual KWin display for one parallel app, off the user's screen, as a
 * user unit with a memory cap. Its socket, its unit, or the problem.
 */
function virtualDisplay(id) {
  const unit = `freeorbit-agent-display-${id}`;
  const socket = `freeorbit-shot-${id}`;
  spawnSync("systemctl", ["--user", "stop", unit]);
  const started = spawnSync("systemd-run", [
    "--user", `--unit=${unit}`, "--collect", "--quiet", "-p", "MemoryMax=1G",
    "kwin_wayland", "--virtual", "--socket", socket, "--width", "1300", "--height", "820", "--no-lockscreen", "--no-global-shortcuts",
  ], { encoding: "utf8" });
  if (started.status !== 0) return { problem: `no virtual display: ${started.stderr.trim()} (needs kwin_wayland)` };
  const path = join(process.env.XDG_RUNTIME_DIR ?? "/run/user/1000", socket);
  for (let i = 0; i < 50 && !existsSync(path); i++) spawnSync("sleep", ["0.1"]);
  if (!existsSync(path)) return { problem: `the virtual display ${socket} did not start` };
  return { socket, unit };
}

/** Shoot every screen, on N apps at once, each its own worker process. Each screen's problem, or null. */
async function shootAll(screens, shots, cache, jobs) {
  if (jobs === 1) return Object.fromEntries(screens.map((screen) => [screen.name, shootScreen(screen, shots, cache)]));
  const lists = splitScreens(screens, jobs);
  // Vite is shared, so it is up before the apps start, or each would start its own.
  const vite = app("vite");
  if (!vite.ok) return Object.fromEntries(screens.map((screen) => [screen.name, `Vite did not start: ${vite.out.trim()}`]));
  const results = await Promise.all(
    lists.map((list, at) => {
      const job = join(OUT, `job-${at + 1}.json`);
      writeFileSync(job, JSON.stringify({ names: list.map((screen) => screen.name), shots, cache: join(cache, String(at + 1)) }));
      // Each app gets its own virtual display, since a window another covers is not painted.
      const display = virtualDisplay(at + 1);
      if (display.problem) return Object.fromEntries(list.map((screen) => [screen.name, display.problem]));
      return new Promise((done) => {
        const child = spawn("node", [fileURLToPath(import.meta.url), "--worker", job], {
          cwd: REPO,
          env: { ...process.env, FREEORBIT_AGENT_INSTANCE: String(at + 1), WAYLAND_DISPLAY: display.socket },
          stdio: ["ignore", "pipe", "inherit"],
        });
        let out = "";
        child.stdout.on("data", (chunk) => (out += chunk));
        child.on("close", () => {
          rmSync(job, { force: true });
          spawnSync("systemctl", ["--user", "stop", display.unit]);
          try {
            done(JSON.parse(out));
          } catch {
            done(Object.fromEntries(list.map((screen) => [screen.name, `worker ${at + 1} stopped: ${out.trim().split("\n").pop()}`])));
          }
        });
      });
    }),
  );
  return Object.assign({}, ...results);
}

/** A worker: shoot its list on its own app, and print each screen's problem as JSON. */
function worker(file) {
  instance = Number(process.env.FREEORBIT_AGENT_INSTANCE ?? 0);
  const { names, shots, cache } = JSON.parse(readFileSync(file, "utf8"));
  const screens = allScreens().filter((screen) => names.includes(screen.name));
  const problems = Object.fromEntries(screens.map((screen) => [screen.name, shootScreen(screen, shots, cache)]));
  app("stop");
  process.stdout.write(JSON.stringify(problems));
}

/**
 * Whether the code review ledger has reviewed or deferred at this commit, so a
 * chunk-end screen review shoots the code the review left. Both are short
 * hashes, of any length.
 */
export function reviewCovers(ledger, head) {
  const at = (pattern) => ledger.match(pattern)?.[1] ?? "";
  const same = (commit) => commit.length >= 7 && (head.startsWith(commit) || commit.startsWith(head));
  return same(at(/^Last reviewed: ([0-9a-f]+)/m)) || same(at(/^Deferred: .*last at ([0-9a-f]+)/m));
}

async function run(args) {
  const screens = allScreens();
  const mode = args.includes("--deep") ? "deep" : args.includes("--light") ? "light" : null;
  if (mode && !args.includes("--force")) {
    const head = execFileSync("git", ["rev-parse", "--short", "HEAD"], { cwd: REPO, encoding: "utf8" }).trim();
    const ledger = readFileSync(join(REPO, "docs/log/review-findings.md"), "utf8");
    if (!reviewCovers(ledger, head)) {
      throw new Error(`a chunk-end screen review waits for the code review: the ledger has not reviewed or deferred at ${head}. Run or defer it first, or pass --force.`);
    }
  }
  const picked = pick(args, screens);
  if (!picked) throw new Error("say --light, --deep, --defer, --chunk N, --all, or screen names; node scope.mjs shows both lists");
  const shots = shotsFor(args, mode);

  // Render the frames in scope, so a pair never shows a stale frame.
  const framed = picked.filter((screen) => screen.framed && parseReach(screen.reach)).map((screen) => screen.name);
  if (framed.length) {
    const rendered = spawnSync("pnpm", ["-s", "design:render", ...framed], { cwd: REPO, encoding: "utf8" });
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
  // The test-data tool is built once, so each start calls it without cargo.
  const built = spawnSync("cargo", ["build", "--quiet", "-p", "freeorbit-testdata"], { cwd: REPO, encoding: "utf8" });
  if (built.status !== 0) throw new Error(`could not build freeorbit-testdata:\n${built.stderr}`);
  // Each scenario is built once for the run, and copied for each start.
  const cache = join(OUT, "scenarios");
  rmSync(cache, { recursive: true, force: true });
  mkdirSync(cache, { recursive: true });
  app("stop");
  const reached = [];
  for (const screen of picked) {
    if (parseReach(screen.reach)) reached.push(screen);
    else notReached.push(`${screen.name} (${screen.reach})`);
  }
  const problems = await shootAll(reached, shots, cache, jobsOf(args));
  for (const screen of reached) {
    const paths = picturePaths(screen.name, shots);
    const problem = problems[screen.name];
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
  rmSync(cache, { recursive: true, force: true });
  writeFileSync(join(LATEST, "hashes.json"), JSON.stringify(latest, null, 1));
  writeFileSync(TO_READ, JSON.stringify(toRead, null, 1));
  writeFileSync(RUN, JSON.stringify({ mode, shots, failed: failed.length }, null, 1));

  console.log(`${picked.length} screens: ${toRead.length} to read, ${picked.length - toRead.length - failed.length - notReached.length} unchanged.`);
  console.log(reachLine(reachCounts(screens)));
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
/** The build order and the done list, for a chunk's stories and status. */
function chunkTexts() {
  const read = (file) => (existsSync(join(REPO, file)) ? readFileSync(join(REPO, file), "utf8") : "");
  return { buildOrder: read("docs/log/build-order.md"), done: read("docs/log/chunks-done.md") };
}

function check() {
  const screens = allScreens();
  const problems = coverage(screens, scenarioNames(), chunkTexts());
  for (const line of problems) console.log(line);
  if (problems.length) {
    console.log(`${problems.length} to fix. See .claude/skills/screen-review/SKILL.md, "The screen list".`);
    process.exitCode = 1;
  } else console.log("Every frame and scenario is on the screen list.");
  console.log(reachLine(reachCounts(screens)));
}

/** Chunk end: every frame showing the chunk's stories is reached, or waits on a later chunk. */
function gate(chunk) {
  const texts = chunkTexts();
  const stories = chunkStories(chunk, [texts.buildOrder, texts.done]);
  if (!stories) throw new Error(`no chunk ${chunk} in the build order or the done list`);
  const problems = gateProblems(allScreens(), chunk, stories);
  for (const line of problems) console.log(line);
  if (problems.length) {
    console.log(`${problems.length} of chunk ${chunk}'s frames are not reached. Reach each, or with Ken's yes name a later chunk: "none, <chunk>: <reason>".`);
    process.exitCode = 1;
  } else console.log(`Every frame showing chunk ${chunk}'s stories is reached or waits on a later chunk.`);
}

function main() {
  const args = process.argv.slice(2);
  if (args.includes("--check")) return check();
  if (args.includes("--gate")) return gate(args[args.indexOf("--gate") + 1]);
  if (args.includes("--accept")) return accept();
  if (args.includes("--defer")) return defer();
  if (args.includes("--sheets")) return sheets();
  if (args.includes("--worker")) return worker(args[args.indexOf("--worker") + 1]);
  return run(args);
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  Promise.resolve()
    .then(main)
    .catch((err) => {
      console.error(err.message);
      process.exit(1);
    });
}
