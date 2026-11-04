#!/usr/bin/env node
// Puts each design frame beside the app in the same state, so a screen that
// does not match its frame is seen at chunk end. Each frame's row in a
// screens.md names how to reach it, in its Reach column:
//
//   `downlink-wait-mixed › go #/plugins/downlink/requests › click Brightcart`
//
// The scenario comes first, then app-testing `run` steps. A Reach of "none"
// means no scenario reaches it yet, and the row says why.
//
//   node frames.mjs --chunk 30          the frames for the chunk's stories
//   node frames.mjs dr-overview ...     these frames
//
// For each frame it writes, under .cache/frames/:
//   <frame>.png         the frame on the left, the app at 1280x800 on the right
//   <frame>-narrow.png  the app at 800x560, the whole page, scrolled and joined
// It reports facts. Reading the pictures and naming the differences is the
// reader's job.

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO = resolve(HERE, "../../../..");
const APP = join(REPO, ".claude/skills/app-testing/scripts/app.mjs");
const OUT = join(REPO, ".cache/frames");
const REVIEW = join(REPO, "docs/design/review");
const NARROW = "800x560";

/** Every screens.md: the app's and each plugin's. */
export function screensFiles(repo = REPO) {
  const files = [join(repo, "docs/app/design/screens.md")];
  const plugins = join(repo, "docs/plugins");
  if (existsSync(plugins)) {
    for (const id of readdirSync(plugins)) files.push(join(plugins, id, "design/screens.md"));
  }
  return files.filter((file) => existsSync(file));
}

/** The frame rows of a screens.md: name, stories, and reach (null when the table has no Reach column). */
export function parseScreens(text) {
  const rows = [];
  let columns = null;
  for (const line of text.split("\n")) {
    if (!line.startsWith("|")) {
      columns = null;
      continue;
    }
    const cells = line.split("|").slice(1, -1).map((cell) => cell.trim());
    if (cells[0] === "Frame") {
      columns = cells;
      continue;
    }
    if (!columns || /^-+$/.test(cells[0])) continue;
    const name = cells[0].match(/^`([^`]+)`/)?.[1];
    if (!name) continue;
    const at = (title) => columns.indexOf(title);
    const stories = (cells[at("Stories")] ?? "").split(",").map((story) => story.trim()).filter(Boolean);
    const reach = at("Reach") >= 0 ? cells[at("Reach")].replace(/^`|`$/g, "") : null;
    rows.push({ name, stories, reach });
  }
  return rows;
}

/** A Reach cell as its scenario and steps, or null when nothing reaches it. */
export function parseReach(reach) {
  if (!reach || /^none\b/i.test(reach)) return null;
  const [scenario, ...steps] = reach.split("›").map((part) => part.trim()).filter(Boolean);
  return { scenario, steps };
}

/** The stories of a chunk, from its row in the build order or the done list. */
export function chunkStories(chunk, texts) {
  for (const text of texts) {
    for (const line of text.split("\n")) {
      if (!line.startsWith(`| ${chunk}. `)) continue;
      return line.split("|")[2].split(",").map((story) => story.trim()).filter(Boolean);
    }
  }
  return null;
}

/** The frames whose stories meet the chunk's. */
export function framesForStories(rows, stories) {
  return rows.filter((row) => row.stories.some((story) => stories.includes(story)));
}

function app(...args) {
  const res = spawnSync("node", [APP, ...args], { cwd: REPO, encoding: "utf8" });
  return { ok: res.status === 0, out: `${res.stdout ?? ""}${res.stderr ?? ""}` };
}

function framePicture(name) {
  for (const area of readdirSync(REVIEW)) {
    const path = join(REVIEW, area, `${name}.png`);
    if (existsSync(path)) return path;
  }
  return null;
}

/** Start the app on the scenario at a size, walk the steps, and save the last shot. */
function shoot(reach, size, step, out) {
  app("stop");
  const start = ["start", "--fresh", "--scenario", reach.scenario];
  if (size) start.push("--size", size);
  const started = app(...start);
  if (!started.ok) return `could not start: ${started.out.trim().split("\n").pop()}`;
  const ran = app("run", ...reach.steps, `${step} ${out}`);
  app("stop");
  if (!ran.ok) return `a step failed: ${ran.out.trim().split("\n").find((line) => line.startsWith("FAIL")) ?? ran.out.trim().split("\n").pop()}`;
  return null;
}

function main(args) {
  const rows = screensFiles().flatMap((file) => parseScreens(readFileSync(file, "utf8")));
  const at = args.indexOf("--chunk");
  let picked;
  if (at >= 0) {
    const texts = ["docs/log/build-order.md", "docs/log/chunks-done.md"]
      .map((file) => join(REPO, file))
      .filter((file) => existsSync(file))
      .map((file) => readFileSync(file, "utf8"));
    const stories = chunkStories(args[at + 1], texts);
    if (!stories) throw new Error(`no chunk ${args[at + 1]} in the build order or the done list`);
    picked = framesForStories(rows, stories);
    console.log(`chunk ${args[at + 1]}: ${stories.join(", ")}, ${picked.length} frames`);
  } else {
    const names = args.filter((arg) => !arg.startsWith("--"));
    if (names.length === 0) throw new Error("usage: frames.mjs --chunk <n> | <frame> ...");
    picked = names.map((name) => rows.find((row) => row.name === name) ?? { name, stories: [], reach: undefined });
  }

  mkdirSync(OUT, { recursive: true });
  for (const row of picked) {
    if (row.reach === undefined) {
      console.log(`${row.name}: no row in any screens.md`);
      continue;
    }
    if (row.reach === null) {
      console.log(`${row.name}: its table has no Reach column`);
      continue;
    }
    const reach = parseReach(row.reach);
    if (!reach) {
      console.log(`${row.name}: not reached (${row.reach})`);
      continue;
    }
    const frame = framePicture(row.name);
    if (!frame) {
      console.log(`${row.name}: no rendered frame; render it with tools/design/render.py`);
      continue;
    }
    const wide = join(OUT, `${row.name}-app.png`);
    const narrow = join(OUT, `${row.name}-narrow.png`);
    const failed = shoot(reach, null, "shot", wide) ?? shoot(reach, NARROW, "page", narrow);
    if (failed) {
      console.log(`${row.name}: ${failed}`);
      continue;
    }
    const pair = join(OUT, `${row.name}.png`);
    const joined = spawnSync("magick", [frame, wide, "+append", pair], { encoding: "utf8" });
    if (joined.status !== 0) {
      console.log(`${row.name}: magick failed: ${joined.stderr.trim()}`);
      continue;
    }
    console.log(`${row.name}: ${pair}\n${" ".repeat(row.name.length + 2)}${narrow}`);
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main(process.argv.slice(2));
  } catch (err) {
    console.error(err.message);
    process.exit(1);
  }
}
