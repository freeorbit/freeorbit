#!/usr/bin/env node
// Makes the promo videos from what `pnpm media:capture` took (D-APP-137): the
// hero loop and the explainer, as media/videos.json lists their scenes. Each
// scene is a shot that slowly zooms, a clip fitted to its length, or a title
// card; words on screen are drawn on it, and the scenes fade into each other.
// The cards and words are drawn by headless Chromium in the site's colours and
// font, so nothing needs a new library. The explainer's captions are written
// as WebVTT beside it, with a still to show before it plays, and the loop also
// as an animated WebP for the README.
//
// Usage: pnpm media:video [name ...]

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import { withBrowser } from "../design/browser.mjs";

import { mediaLength, needTools } from "./capture.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
const WIDTH = 1200;
const HEIGHT = 760;
const FPS = 30;
/** How far a shot zooms in over its scene, so a still never looks stuck (D-APP-130). */
const ZOOM = 0.04;
/** The README loop's source quality: near lossless, so its WebP is encoded once (D-APP-163). */
const WEBP_SOURCE_CRF = 10;

/** Each scene's start in the joined video: every fade overlaps the scene before it. */
export function sceneStarts(scenes, fade) {
  const starts = [];
  let at = 0;
  for (const scene of scenes) {
    starts.push(at);
    at += scene.seconds - fade;
  }
  return starts;
}

/** The joined video's length. */
export function totalLength(scenes, fade) {
  return scenes.reduce((sum, scene) => sum + scene.seconds, 0) - fade * (scenes.length - 1);
}

/** A time as WebVTT writes it: 00:01:02.500. */
export function vttTime(seconds) {
  const ms = Math.round(seconds * 1000);
  const h = String(Math.floor(ms / 3600000)).padStart(2, "0");
  const m = String(Math.floor(ms / 60000) % 60).padStart(2, "0");
  const s = String(Math.floor(ms / 1000) % 60).padStart(2, "0");
  return `${h}:${m}:${s}.${String(ms % 1000).padStart(3, "0")}`;
}

/**
 * The captions as WebVTT: each scene's lines share its time evenly, from its
 * start until the next scene starts. A scene's label leads each of its lines
 * as a `label` span, which the site draws small above the sentence
 * (D-APP-141), so the explainer has one place to read.
 */
export function captions(scenes, fade) {
  const starts = sceneStarts(scenes, fade);
  const end = totalLength(scenes, fade);
  const cues = [];
  scenes.forEach((scene, i) => {
    const lines = [scene.caption ?? []].flat();
    if (lines.length === 0) return;
    const from = starts[i];
    const to = i + 1 < scenes.length ? starts[i + 1] : end;
    const step = (to - from) / lines.length;
    const label = scene.label ? `<c.label>${scene.label}</c>\n` : "";
    lines.forEach((line, n) => cues.push(`${vttTime(from + n * step)} --> ${vttTime(from + (n + 1) * step)}\n${label}${line}`));
  });
  return `WEBVTT\n\n${cues.join("\n\n")}\n`;
}

/** How a clip fits its scene: played faster when it is longer, and its last frame held when it is shorter. */
export function clipFilter(length, seconds) {
  const speed = length > seconds ? seconds / length : 1;
  return `setpts=(PTS-STARTPTS)*${speed.toFixed(4)},fps=${FPS},tpad=stop_mode=clone:stop_duration=${seconds},trim=duration=${seconds}`;
}

/**
 * A slow zoom into the middle of a picture. zoompan rounds its crop to whole
 * pixels each frame, so the picture wobbled as it zoomed; perspective samples
 * between pixels, so the zoom glides (troubleshooting).
 */
export function zoomFilter(seconds, zoom = ZOOM) {
  const frames = Math.round(seconds * FPS);
  const keep = `(1/(1+${zoom}*in/${frames}))`;
  const mx = `W*(1-${keep})/2`;
  const my = `H*(1-${keep})/2`;
  const corners = `x0='${mx}':y0='${my}':x1='W-${mx}':y1='${my}':x2='${mx}':y2='H-${my}':x3='W-${mx}':y3='H-${my}'`;
  return `fps=${FPS},perspective=${corners}:interpolation=cubic:eval=frame,trim=duration=${seconds}`;
}

/** How the words come in: they fade in and rise this many pixels, easing out, as the site's sections do. */
const RISE = 14;
const WORDS_IN = 0.3;
const WORDS_FADE = 0.5;
/** The words' offset at time t: RISE pixels low at first, easing up to their place. */
export const riseExpr = `${RISE}*pow(1-min(1,max(0,(t-${WORDS_IN})/${WORDS_FADE})),3)`;

/**
 * The ffmpeg graph that joins the scenes: each one fitted, then a fade from
 * each into the next. Words sit on a black box with a blue glow (D-APP-142),
 * rising into place as they fade in.
 */
export function joinGraph(scenes, fade, lengths, zoom = ZOOM) {
  const parts = [];
  let input = 0;
  scenes.forEach((scene, i) => {
    const source = `[${input++}:v]`;
    const fit = scene.from && lengths[i] ? clipFilter(lengths[i], scene.seconds) : zoomFilter(scene.seconds, zoom);
    if (scene.words) {
      const words = `[${input++}:v]`;
      parts.push(`${source}${fit},format=rgba[b${i}]`);
      parts.push(`${words}format=rgba,fade=t=in:st=${WORDS_IN}:d=${WORDS_FADE}:alpha=1[w${i}]`);
      parts.push(`[b${i}][w${i}]overlay=y='${riseExpr}':eval=frame:shortest=1,format=yuv420p,settb=AVTB[s${i}]`);
    } else {
      parts.push(`${source}${fit},format=yuv420p,settb=AVTB[s${i}]`);
    }
  });
  const starts = sceneStarts(scenes, fade);
  let last = "[s0]";
  for (let i = 1; i < scenes.length; i++) {
    const out = i === scenes.length - 1 ? "[joined]" : `[x${i}]`;
    // Two cards in a row dip through black, so their words never overlap.
    const transition = scenes[i - 1].card && scenes[i].card ? "fadeblack" : "fade";
    parts.push(`${last}[s${i}]xfade=transition=${transition}:duration=${fade}:offset=${starts[i].toFixed(3)}${out}`);
    last = out;
  }
  if (scenes.length === 1) parts.push("[s0]null[joined]");
  const end = totalLength(scenes, fade);
  parts.push(`[joined]fade=t=in:d=0.4,fade=t=out:st=${(end - 0.4).toFixed(3)}:d=0.4[out]`);
  return parts.join(";");
}

/** The site's colours for a theme, read from its tokens, so the cards match the page. */
export function themeColours(css, theme) {
  const colours = {};
  for (const match of css.matchAll(/--(color-[\w-]+):\s*light-dark\((#[0-9a-f]{6}),\s*(#[0-9a-f]{6})\)/gi)) {
    colours[match[1]] = theme === "light" ? match[2] : match[3];
  }
  return colours;
}

/** The site's raw value of each token named, such as the caption box's, so the film's words match the site's captions (UI-045). */
export function tokenValues(css, names) {
  const values = {};
  for (const name of names) {
    const match = new RegExp(`--${name}:\\s*([^;]+);`).exec(css);
    if (!match) throw new Error(`site/src/styles/tokens.css has no --${name}`);
    values[name] = match[1].replace(/\s+/g, " ").trim();
  }
  return values;
}

/** The caption tokens the words are drawn with. */
export const CAPTION_TOKENS = ["caption-box", "caption-glow"];

const escape = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;");

/** One page holding every card and every set of words of a video, each a full frame, one under another. */
export function overlayPage(scenes, colours, icon, tokens = {}) {
  const frames = [];
  for (const scene of scenes) {
    if (scene.card) {
      const sub = scene.sub ? `<p class="sub">${escape(scene.sub)}</p>` : "";
      frames.push(`<section class="card"><img src="${icon}" alt=""><h1>${escape(scene.card)}</h1>${sub}</section>`);
    }
    if (scene.words) frames.push(`<section class="words"><span>${escape(scene.words)}</span></section>`);
  }
  const c = (name) => colours[name] ?? "#888888";
  const page = `<!doctype html><meta charset="utf-8"><style>
    :root { --color-accent: ${c("color-accent")}; ${Object.entries(tokens).map(([name, value]) => `--${name}: ${value};`).join(" ")} }
    * { margin: 0; box-sizing: border-box; }
    html, body { background: transparent; font-family: "Noto Sans", sans-serif; }
    section { width: ${WIDTH}px; height: ${HEIGHT}px; display: flex; flex-direction: column; align-items: center; overflow: hidden; }
    .card { justify-content: center; gap: 28px; padding: 0 120px; text-align: center; color: ${c("color-text")};
      background: radial-gradient(900px 420px at 75% 10%, ${c("color-page-raised")}, ${c("color-page")}); }
    .card img { width: 112px; height: 112px; }
    .card h1 { font-size: 60px; line-height: 1.12; font-weight: 700; letter-spacing: -0.01em; }
    .card .sub { font-size: 28px; color: ${c("color-accent")}; }
    .words { justify-content: flex-end; padding-bottom: 44px; }
    .words span { padding: 14px 30px; border-radius: 16px; font-size: 32px; font-weight: 600; color: ${c("color-text")};
      background: var(--caption-box); box-shadow: var(--caption-glow), 0 10px 36px rgb(0 0 0 / 0.4); }
  </style><body>${frames.join("")}</body>`;
  return { page, count: frames.length };
}

function run(cmd, args) {
  const result = spawnSync(cmd, args, { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  if (result.status !== 0) throw new Error(`${cmd} failed: ${`${result.stderr ?? ""}${result.stdout ?? ""}`.trim().slice(-2000) || result.error?.message}`);
  return result.stdout;
}


/**
 * Draws the cards and words with the design tools' headless Chromium, which
 * waits for the fonts, one clipped picture a frame on a clear ground (MOD-383).
 */
async function drawOverlays(video, work) {
  const css = readFileSync(join(ROOT, "site/src/styles/tokens.css"), "utf8");
  const icon = pathToFileURL(join(ROOT, "apps/desktop/src-tauri/icons/icon.svg")).href;
  const { page, count } = overlayPage(video.scenes, themeColours(css, video.theme), icon, tokenValues(css, CAPTION_TOKENS));
  if (count === 0) return [];
  const html = join(work, "overlays.html");
  writeFileSync(html, page);
  return withBrowser(async ({ browser }) => {
    await browser.open(pathToFileURL(html).href, WIDTH, HEIGHT * count);
    await browser.evaluate("document.fonts.ready.then(() => true)");
    await browser.command("Emulation.setDefaultBackgroundColorOverride", { color: { r: 0, g: 0, b: 0, a: 0 } });
    const files = [];
    for (let n = 0; n < count; n++) {
      const file = join(work, `overlay-${n}.png`);
      const clip = { x: 0, y: n * HEIGHT, width: WIDTH, height: HEIGHT, scale: 1 };
      const { data } = await browser.command("Page.captureScreenshot", { format: "png", clip, captureBeyondViewport: true });
      writeFileSync(file, Buffer.from(data, "base64"));
      files.push(file);
    }
    return files;
  });
}

async function build(video, fade) {
  const work = join(ROOT, ".cache/video", video.name);
  rmSync(work, { recursive: true, force: true });
  mkdirSync(work, { recursive: true });
  const overlays = await drawOverlays(video, work);
  const inputs = [];
  const lengths = [];
  let next = 0;
  for (const scene of video.scenes) {
    if (scene.card) {
      inputs.push("-loop", "1", "-framerate", String(FPS), "-t", String(scene.seconds), "-i", overlays[next++]);
      lengths.push(0);
    } else {
      const clip = join(ROOT, "media", `${scene.from}-${video.theme}.mp4`);
      const shot = join(ROOT, "media", `${scene.from}-${video.theme}.png`);
      if (existsSync(clip)) {
        inputs.push("-i", clip);
        lengths.push(mediaLength(clip));
      } else if (existsSync(shot)) {
        inputs.push("-loop", "1", "-framerate", String(FPS), "-t", String(scene.seconds), "-i", shot);
        lengths.push(0);
      } else {
        throw new Error(`media/${scene.from}-${video.theme} is neither a clip nor a shot: add it to media/shots.json and run pnpm media:capture`);
      }
    }
    if (scene.words) {
      inputs.push("-loop", "1", "-framerate", String(FPS), "-t", String(scene.seconds), "-i", overlays[next++]);
    }
  }
  const file = join(ROOT, "media", `${video.name}-${video.theme}.mp4`);
  const graph = joinGraph(video.scenes, fade, lengths, Number(process.env.VIDEO_ZOOM ?? video.zoom ?? ZOOM));
  run("ffmpeg", ["-loglevel", "error", "-y", ...inputs, "-filter_complex", graph, "-map", "[out]", "-c:v", "libx264", "-preset", "slow", "-crf", String(process.env.VIDEO_CRF ?? video.crf ?? 30), "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-an", file]);
  const made = [file];
  // A video with a budget, such as the hero loop's 1 MB (D-APP-140), is named when over it.
  if (video.budgetKB && statSync(file).size > video.budgetKB * 1024) console.log(`  media/${video.name}-${video.theme}.mp4 is over its ${video.budgetKB} KB budget (docs/app/hot-paths.md): shorten it or raise its crf`);
  if (video.captions) {
    writeFileSync(join(ROOT, video.captions), captions(video.scenes, fade));
    made.push(join(ROOT, video.captions));
  }
  if (video.poster !== undefined) {
    const poster = join(ROOT, "media", `${video.name}-${video.theme}.webp`);
    run("ffmpeg", ["-loglevel", "error", "-y", "-ss", String(video.poster), "-i", file, "-frames:v", "1", "-c:v", "libwebp", "-quality", "82", poster]);
    made.push(poster);
  }
  if (video.webp) {
    // From a near-lossless copy at full width, not the budgeted MP4, so the
    // README's loop is not compressed twice or shrunk (D-APP-163).
    const source = join(work, "webp-source.mp4");
    run("ffmpeg", ["-loglevel", "error", "-y", ...inputs, "-filter_complex", graph, "-map", "[out]", "-c:v", "libx264", "-preset", "slow", "-crf", String(WEBP_SOURCE_CRF), "-pix_fmt", "yuv420p", "-an", source]);
    const webp = join(ROOT, video.webp);
    run("ffmpeg", ["-loglevel", "error", "-y", "-i", source, "-vf", `fps=${video.webpFps ?? 10}`, "-c:v", "libwebp_anim", "-quality", String(video.webpQuality ?? 75), "-compression_level", "6", "-loop", "0", "-an", webp]);
    // The README's loop has its own budget (STD-025), under GitHub's 10 MB.
    if (video.webpBudgetKB && statSync(webp).size > video.webpBudgetKB * 1024) console.log(`  ${video.webp} is over its ${video.webpBudgetKB} KB budget (docs/app/hot-paths.md): shorten the loop or lower its quality`);
    made.push(webp);
  }
  rmSync(work, { recursive: true, force: true });
  console.log(`${video.name}: ${totalLength(video.scenes, fade).toFixed(1)} s`);
  for (const f of made) console.log(`  ${f.slice(ROOT.length + 1)}: ${Math.round(statSync(f).size / 1024)} KB`);
}

async function main() {
  needTools(["ffmpeg", "ffprobe"]);
  const spec = JSON.parse(readFileSync(join(ROOT, "media/videos.json"), "utf8"));
  const names = process.argv.slice(2);
  const unknown = names.filter((name) => !spec.videos.some((video) => video.name === name));
  if (unknown.length > 0) throw new Error(`not in media/videos.json: ${unknown.join(", ")}`);
  for (const video of spec.videos) if (names.length === 0 || names.includes(video.name)) await build(video, spec.fade);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    await main();
  } catch (error) {
    console.log(error.message);
    process.exit(1);
  }
}
