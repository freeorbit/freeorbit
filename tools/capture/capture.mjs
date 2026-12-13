#!/usr/bin/env node
// Shoots the real app for the README, the website, and the video (CH-48,
// D-APP-116). Each entry in media/shots.json names a Reach, as the screen
// lists write it: a test-data scenario, then `wf app` run steps. The app runs
// on a hidden Xvfb display, so nothing opens on the person's screen and KDE's
// Wayland asks no permission. A shot is one picture of the window; a clip
// records the window with ffmpeg while its steps run. Each is taken in the
// themes it names and written to media/<name>-<theme>.png or .mp4.
//
// pnpm media:capture              every entry
// pnpm media:capture catalog      only the entries named

import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

import { stopScreenMail } from "../testdata-cli/app-hooks.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
export const MANIFEST = "media/shots.json";
export const OUT = "media";
/** README video limit on a free GitHub plan. */
export const CLIP_LIMIT = 10 * 1024 * 1024;
/** A clip on freeorbit.org, as docs/app/hot-paths.md budgets it (STD-024): about 150 KB. */
export const CLIP_BUDGET = 150 * 1024;
const INSTANCE = "8";
const SCREEN = "1920x1200";
const THEMES = ["light", "dark"];

/** A Reach split into its scenario and its run steps, or throws. */
export function parseReach(reach) {
  const parts = reach.split(" › ").map((part) => part.trim());
  const [scenario, ...steps] = parts;
  if (!/^[a-z0-9-]+$/.test(scenario ?? "")) throw new Error(`"${reach}" does not start with a scenario name`);
  if (steps.length > 0 && !steps[0].startsWith("go #/")) throw new Error(`"${reach}" must go to a page first, with go #/...`);
  return { scenario, steps };
}

/** Every job the manifest asks for, one per entry and theme, after checking each entry. */
export function plan(manifest, names = []) {
  const unknown = names.filter((name) => !manifest.some((entry) => entry.name === name));
  if (unknown.length > 0) throw new Error(`${MANIFEST} has no ${unknown.join(", ")}`);
  const jobs = [];
  for (const entry of manifest) {
    if (names.length > 0 && !names.includes(entry.name)) continue;
    if (!/^[a-z0-9-]+$/.test(entry.name ?? "")) throw new Error(`a name must be lowercase words joined by dashes: ${entry.name}`);
    if (!["shot", "clip"].includes(entry.kind)) throw new Error(`${entry.name}: kind is shot or clip`);
    if (!/^\d+x\d+$/.test(entry.size ?? "")) throw new Error(`${entry.name}: size is WIDTHxHEIGHT, such as 1200x760`);
    const themes = entry.themes ?? THEMES;
    const wrong = themes.filter((theme) => !THEMES.includes(theme));
    if (wrong.length > 0) throw new Error(`${entry.name}: themes are light and dark, not ${wrong.join(", ")}`);
    const { scenario, steps } = parseReach(entry.reach);
    for (const theme of themes) {
      const file = join(OUT, `${entry.name}-${theme}.${entry.kind === "shot" ? "png" : "mp4"}`);
      jobs.push({ name: entry.name, kind: entry.kind, size: entry.size, scenario, steps, theme, file, then: entry.then ?? [] });
    }
  }
  return jobs;
}

/** The first display number from :90 with no X server on it. */
export function freeDisplay(taken) {
  for (let n = 90; n < 200; n++) if (!taken.includes(`X${n}`)) return n;
  throw new Error("no free X display between :90 and :199");
}

/** ffmpeg's arguments to grab the window's corner of the display: one frame, or a recording until stopped. */
export function grabArgs(display, size, file, recording) {
  const input = ["-loglevel", "error", "-y", "-f", "x11grab", "-draw_mouse", "0", "-video_size", size];
  if (!recording) return [...input, "-i", `:${display}`, "-frames:v", "1", file];
  return [...input, "-framerate", "30", "-i", `:${display}`, "-c:v", "libx264", "-preset", "ultrafast", "-qp", "0", file];
}

/** ffmpeg's arguments to make a raw recording small enough for a README, with no sound, played through `filter` when one is given. */
export function encodeArgs(raw, file, filter = null) {
  const play = filter ? ["-filter_complex", filter, "-map", "[out]"] : [];
  return ["-loglevel", "error", "-y", "-i", raw, ...play, "-c:v", "libx264", "-preset", "slow", "-crf", "28", "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-an", file];
}

/** What to say of a clip's size: always its size, and when it is over the site's budget or the README's limit. */
export function clipNotes(file, bytes) {
  const notes = [`${file}: ${Math.round(bytes / 1024)} KB`];
  if (bytes > CLIP_LIMIT) notes.push(`${file} is over 10 MB, too big for the README: shorten its steps`);
  else if (bytes > CLIP_BUDGET) notes.push(`${file} is over the site's 150 KB a clip (docs/app/hot-paths.md): shorten its steps`);
  return notes;
}

/** A stretch with nothing changing on screen shows this long as it was, a pause to read, and plays the rest faster, so a clip never looks stuck (D-APP-130). */
export const STILL_AT_LEAST = 1.5;
/** How much faster the rest of a still stretch plays. */
export const STILL_SPEED = 6;

/** Each still stretch, as [start, end] seconds, from ffmpeg's freezedetect lines; one still at the end runs to `total`. */
export function stillStretches(log, total) {
  const stretches = [];
  for (const line of log.split("\n")) {
    const start = /freeze_start: ([\d.]+)/.exec(line);
    if (start) stretches.push([Number(start[1]), total]);
    const end = /freeze_end: ([\d.]+)/.exec(line);
    if (end && stretches.length > 0) stretches[stretches.length - 1][1] = Number(end[1]);
  }
  return stretches.filter(([from, to]) => to - from >= STILL_AT_LEAST);
}

/** An ffmpeg filter that keeps each still stretch's first `STILL_AT_LEAST` seconds, plays the rest of it `STILL_SPEED` times faster, and the rest of the clip as it was; null when there is none. */
export function speedFilter(stretches, total) {
  if (stretches.length === 0) return null;
  const parts = [];
  let at = 0;
  for (const [from, to] of stretches) {
    const hold = Math.min(to, from + STILL_AT_LEAST);
    if (hold > at) parts.push([at, hold, 1]);
    if (to > hold) parts.push([hold, to, STILL_SPEED]);
    at = to;
  }
  if (at < total) parts.push([at, total, 1]);
  const trims = parts.map(([from, to, speed], i) => `[0:v]trim=start=${from}:end=${to},setpts=(PTS-STARTPTS)/${speed}[p${i}]`);
  return `${trims.join(";")};${parts.map((_, i) => `[p${i}]`).join("")}concat=n=${parts.length}:v=1:a=0[out]`;
}

/** The page script that sets the theme through the app's own command, then reloads so the page reads it. */
export function themeScript(theme) {
  return `window.__TAURI_INTERNALS__.invoke('set_appearance', { appearance: '${theme}', accent: document.documentElement.dataset.accent ?? 'amber' }).then(() => location.reload())`;
}

function app(env, args) {
  const result = spawnSync("pnpm", ["-s", "app", ...args], { cwd: ROOT, env, encoding: "utf8" });
  if (result.status !== 0) throw new Error(`wf app ${args[0]} failed:\n${(result.stdout + result.stderr).trim()}`);
  return result.stdout;
}

/** A command run the way the test-data hooks run one: its output, and whether it worked. */
function run(cmd, args, options = {}) {
  const result = spawnSync(cmd, args, { ...options, encoding: "utf8" });
  return { ok: result.status === 0, out: `${result.stdout ?? ""}${result.stderr ?? ""}` };
}

/** A recording's length in seconds, read by ffprobe; throws unless it is positive and finite, since a length not read cuts or misfits a clip (ERR-096, ERR-097). */
export function mediaLength(file) {
  const probe = spawnSync("ffprobe", ["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", file], { encoding: "utf8" });
  const total = probe.status === 0 ? Number(probe.stdout.trim()) : Number.NaN;
  if (!(total > 0) || !Number.isFinite(total)) throw new Error(`ffprobe could not read the length of ${file}: ${(probe.stderr ?? "").trim()}`);
  return total;
}

/** Throws with the doc to read when one of the tools is not installed. */
export function needTools(tools) {
  for (const tool of tools) {
    if (spawnSync("sh", ["-c", `command -v ${tool}`]).status !== 0) throw new Error(`${tool} is not installed; see docs/app/media-capture.md`);
  }
}

/** A raw recording's still stretches and its length, read by ffmpeg. Frames a quarter second apart are compared, and the raw is lossless, so a count ticking or an icon turning is not still. */
function stills(raw) {
  const total = mediaLength(raw);
  const scan = spawnSync("ffmpeg", ["-hide_banner", "-i", raw, "-vf", `fps=4,freezedetect=n=0.00001:d=${STILL_AT_LEAST}`, "-map", "0:v", "-f", "null", "-"], { encoding: "utf8" });
  return [stillStretches(scan.stderr, total), total];
}

function ffmpeg(args) {
  const result = spawnSync("ffmpeg", args, { encoding: "utf8" });
  if (result.status !== 0) throw new Error(`ffmpeg failed: ${result.stderr.trim()}`);
}

async function startDisplay() {
  const taken = existsSync("/tmp/.X11-unix") ? readdirSync("/tmp/.X11-unix") : [];
  const display = freeDisplay(taken);
  const server = spawn("Xvfb", [`:${display}`, "-screen", "0", `${SCREEN}x24`, "-nolisten", "tcp"], { stdio: "ignore" });
  const socket = `/tmp/.X11-unix/X${display}`;
  for (let tries = 0; tries < 50 && !existsSync(socket); tries++) await delay(100);
  if (!existsSync(socket)) throw new Error(`Xvfb did not start on :${display}`);
  return { display, stop: () => server.kill() };
}

/**
 * The environment the app gets: the hidden display, X11, software painting,
 * an instance of its own, and motion, which a test build otherwise holds
 * still. WebKit's DMA-BUF renderer stays on: turned off, the page never loads
 * on Xvfb (troubleshooting).
 */
function appEnv(display) {
  const env = { ...process.env, DISPLAY: `:${display}`, GDK_BACKEND: "x11", LIBGL_ALWAYS_SOFTWARE: "1", FREEORBIT_AGENT_MOTION: "1" };
  env.FREEORBIT_AGENT_INSTANCE = INSTANCE;
  delete env.WAYLAND_DISPLAY;
  return env;
}

async function record(display, job, env, file) {
  const raw = join(ROOT, ".cache/capture", `${job.name}-${job.theme}.raw.mkv`);
  const ffmpegRun = spawn("ffmpeg", grabArgs(display, job.size, raw, true), { stdio: ["pipe", "ignore", "pipe"] });
  let errors = "";
  ffmpegRun.stderr.on("data", (chunk) => (errors += chunk));
  try {
    app(env, ["run", "wait 700", ...job.then, "wait 700"]);
  } finally {
    ffmpegRun.stdin.write("q");
    await new Promise((done) => ffmpegRun.on("close", done));
  }
  if (!existsSync(raw)) throw new Error(`the recording failed: ${errors.trim()}`);
  const [stretches, total] = stills(raw);
  if (stretches.length > 0) console.log(`  ${job.file}: ${stretches.map(([from, to]) => `${from.toFixed(1)}-${to.toFixed(1)}s`).join(", ")} of ${total.toFixed(1)}s still, past ${STILL_AT_LEAST}s played ${STILL_SPEED} times faster`);
  ffmpeg(encodeArgs(raw, file, speedFilter(stretches, total)));
  rmSync(raw);
}

async function take(display, job, env) {
  const file = join(ROOT, job.file);
  // A clip starts on an empty test mail server, so a copy shot in one theme
  // leaves nothing for the next theme's copy to find (D-APP-130).
  if (job.kind === "clip") stopScreenMail(ROOT, run);
  app(env, ["start", "--fresh", "--scenario", job.scenario, "--size", job.size, "--cache", join(ROOT, ".cache/capture/scenarios")]);
  try {
    app(env, ["eval", themeScript(job.theme)]);
    app(env, ["run", "wait 1000", ...job.steps, "wait 400"]);
    if (job.kind === "shot") {
      const temp = `${file}.part.png`;
      ffmpeg(grabArgs(display, job.size, temp, false));
      renameSync(temp, file);
    } else {
      await record(display, job, env, file);
      for (const line of clipNotes(job.file, statSync(file).size)) console.log(`  ${line}`);
    }
  } finally {
    app(env, ["stop"]);
  }
  console.log(`  ${job.file}`);
}

async function main() {
  const jobs = plan(JSON.parse(readFileSync(join(ROOT, MANIFEST), "utf8")), process.argv.slice(2));
  needTools(["Xvfb", "ffmpeg", "ffprobe"]);
  mkdirSync(join(ROOT, ".cache/capture"), { recursive: true });
  mkdirSync(join(ROOT, OUT), { recursive: true });
  const { display, stop } = await startDisplay();
  const env = appEnv(display);
  // Ctrl-C stops the app before its display, as a finished run does (ERR-093).
  process.on("SIGINT", () => {
    try {
      app(env, ["stop"]);
    } finally {
      stop();
      process.exit(130);
    }
  });
  console.log(`Capturing ${jobs.length} on hidden display :${display}`);
  try {
    for (const job of jobs) await take(display, job, env);
  } finally {
    stop();
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch((error) => {
    console.log(error.message);
    process.exit(1);
  });
}
