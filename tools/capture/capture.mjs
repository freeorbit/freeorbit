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

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
export const MANIFEST = "media/shots.json";
export const OUT = "media";
/** README video limit on a free GitHub plan. */
export const CLIP_LIMIT = 10 * 1024 * 1024;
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

/** ffmpeg's arguments to make a raw recording small enough for a README, with no sound. */
export function encodeArgs(raw, file) {
  return ["-loglevel", "error", "-y", "-i", raw, "-c:v", "libx264", "-preset", "slow", "-crf", "28", "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-an", file];
}

/** The page script that sets the theme through the app's own command, then reloads so the page reads it. */
export function themeScript(theme) {
  return `window.__TAURI_INTERNALS__.invoke('set_appearance', { appearance: '${theme}', accent: document.documentElement.dataset.accent ?? 'blue' }).then(() => location.reload())`;
}

function app(env, args) {
  const result = spawnSync("pnpm", ["-s", "app", ...args], { cwd: ROOT, env, encoding: "utf8" });
  if (result.status !== 0) throw new Error(`wf app ${args[0]} failed:\n${(result.stdout + result.stderr).trim()}`);
  return result.stdout;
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

/** The environment the app gets: the hidden display, X11, software painting, and an instance of its own. */
function appEnv(display) {
  const env = { ...process.env, DISPLAY: `:${display}`, GDK_BACKEND: "x11", WEBKIT_DISABLE_DMABUF_RENDERER: "1", LIBGL_ALWAYS_SOFTWARE: "1" };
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
  ffmpeg(encodeArgs(raw, file));
  rmSync(raw);
}

async function take(display, job, env) {
  const file = join(ROOT, job.file);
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
      if (statSync(file).size > CLIP_LIMIT) console.log(`  ${job.file} is over 10 MB, too big for the README: shorten its steps`);
    }
  } finally {
    app(env, ["stop"]);
  }
  console.log(`  ${job.file}`);
}

async function main() {
  const jobs = plan(JSON.parse(readFileSync(join(ROOT, MANIFEST), "utf8")), process.argv.slice(2));
  for (const tool of ["Xvfb", "ffmpeg"]) {
    if (spawnSync("sh", ["-c", `command -v ${tool}`]).status !== 0) throw new Error(`${tool} is not installed; see docs/app/media-capture.md`);
  }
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
