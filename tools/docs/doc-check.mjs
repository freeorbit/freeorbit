#!/usr/bin/env node
// Facts about the docs that nobody checks by hand: links that lead nowhere,
// a doc missing from the index, story IDs no story file defines, frames missing
// from their screen list or storyboard, a chunk whose status does not match its
// place, and an area's step that does not start with a status word.
// It reads the docs' shape and knows no feature.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { screenLists, storyboard, storyboardPath } from "../design/storyboard.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
const INDEX = "docs/README.md";
// Research and past findings quote what was true then.
const HISTORY = /^docs\/(research\/|log\/review-findings|log\/decisions|log\/efficiency-log)/;
const STORY_FILES = /^docs\/(app|plugins\/[^/]+)\/user-stories\.md$/;
const BUILD_ORDER = "docs/log/build-order.md";
const CHUNKS_DONE = "docs/log/chunks-done.md";
const CHUNK_GROUPS = ["In progress", "Waiting", "Not started"];
const STEP_WORDS = ["Done", "Waiting on Ken", "In progress", "Not started"];

/** Every link target in Markdown text, leaving out code. */
export function links(text) {
  const plain = text.replace(/```[\s\S]*?```/g, "").replace(/`[^`\n]*`/g, "");
  return [...plain.matchAll(/\]\(([^)\s]+)\)/g)].map((match) => match[1]);
}

/** A heading's anchor, as GitHub makes it. */
export function anchor(heading) {
  return heading
    .replace(/[`*]/g, "")
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s_-]/gu, "")
    .replace(/\s/g, "-");
}

/** The anchors a Markdown file offers. */
export function anchors(text) {
  const plain = text.replace(/```[\s\S]*?```/g, "");
  return new Set([...plain.matchAll(/^#{1,6}\s+(.+)$/gm)].map((match) => anchor(match[1])));
}

/** Story IDs a text names, such as GM-29. Ranges and test IDs do not count. */
export function storyIds(text) {
  return new Set([...text.matchAll(/\b(GM|DR|APP)-(\d{2})\b/g)].map((match) => `${match[1]}-${match[2]}`));
}

/** Each chunk row in a text: its name, the heading above it, and its status. */
export function chunkRows(text) {
  const rows = [];
  let group = "";
  let column = -1;
  for (const line of text.split("\n")) {
    group = line.match(/^#{2,3}\s+(.+)$/)?.[1] ?? group;
    const cells = line.split("|").map((cell) => cell.trim());
    if (!line.startsWith("|")) column = -1;
    else if (cells[1] === "Chunk") column = cells.indexOf("Status");
    else if (column > 0 && !/^-+$/.test(cells[1])) rows.push({ chunk: cells[1], group, status: cells[column] });
  }
  return rows;
}

/** Each area row in the Areas table: its name and one cell per step. */
export function areaRows(text) {
  const rows = [];
  let steps = null;
  for (const line of text.split("\n")) {
    const cells = line.split("|").slice(1, -1).map((cell) => cell.trim());
    if (!line.startsWith("|")) steps = null;
    else if (cells[0] === "Area" && cells.includes("Stories")) steps = cells.slice(1);
    else if (steps && !/^-+$/.test(cells[0])) {
      const area = cells[0].replace(/^\[(.+)\]\(.*\)$/, "$1");
      rows.push({ area, steps: Object.fromEntries(steps.map((step, i) => [step, cells[i + 1] ?? ""])) });
    }
  }
  return rows;
}

/** Area cells that do not start with a status word. */
function checkAreas(files) {
  return areaRows(files(BUILD_ORDER)).flatMap((row) =>
    Object.entries(row.steps)
      .filter(([, cell]) => !STEP_WORDS.some((word) => cell.startsWith(word)))
      .map(([step, cell]) => `${BUILD_ORDER}: ${row.area} ${step} says "${cell}", not one of ${STEP_WORDS.join(", ")}`),
  );
}

/** Chunk rows whose status is not the word their place calls for. */
function checkChunks(files) {
  const open = chunkRows(files(BUILD_ORDER))
    .filter((row) => !CHUNK_GROUPS.includes(row.status) || row.status !== row.group)
    .map((row) => `${BUILD_ORDER}: ${row.chunk} says ${row.status} under ${row.group}`);
  const done = chunkRows(files(CHUNKS_DONE))
    .filter((row) => row.status !== "Done")
    .map((row) => `${CHUNKS_DONE}: ${row.chunk} says ${row.status}`);
  return [...open, ...done];
}

/** The problems in one doc's links. */
function checkLinks(path, text, files) {
  const problems = [];
  for (const target of links(text)) {
    if (/^[a-z]+:/i.test(target)) continue;
    const [file, fragment] = target.split("#");
    const to = file ? relative(ROOT, resolve(ROOT, dirname(path), file)) : path;
    if (!existsSync(join(ROOT, to))) {
      problems.push(`${path}: no file ${target}`);
    } else if (fragment && to.endsWith(".md") && !anchors(files(to)).has(fragment)) {
      problems.push(`${path}: no heading ${target}`);
    }
  }
  return problems;
}

/** A doc the index leaves out. */
function checkIndex(docs, files) {
  const listed = links(files(INDEX)).map((target) => relative(ROOT, resolve(ROOT, "docs", target.split("#")[0])));
  const known = new Set(listed);
  return docs
    .filter((path) => path !== INDEX && !HISTORY.test(path) && !known.has(path) && !/\/design\/(frames|review)\//.test(path))
    .map((path) => `${INDEX}: no row for ${path}`);
}

/** Story IDs named anywhere with no story behind them. */
function checkStories(docs, files) {
  const defined = new Set();
  for (const path of docs.filter((doc) => STORY_FILES.test(doc))) {
    for (const match of files(path).matchAll(/^#{2,4}\s+((?:GM|DR|APP)-\d{2})\b/gm)) defined.add(match[1]);
  }
  const problems = [];
  for (const path of docs.filter((doc) => !HISTORY.test(doc))) {
    for (const id of storyIds(files(path))) {
      if (!defined.has(id)) problems.push(`${path}: no story ${id}`);
    }
  }
  return problems;
}

/** Frames with no row in their area's screen list, rows with no frame, and a stale storyboard. */
function checkFrames(tracked, files) {
  const problems = [];
  for (const [area, list] of screenLists(tracked)) {
    const frames = tracked
      .filter((path) => path.startsWith(`docs/design/frames/${area}/`) && path.endsWith(".html"))
      .map((path) => path.split("/").pop().replace(".html", ""));
    const rows = [...files(list).matchAll(/^\| `([a-z0-9-]+)` \|/gm)].map((match) => match[1]);
    for (const frame of frames) if (!rows.includes(frame)) problems.push(`${list}: no row for ${frame}`);
    for (const row of rows) if (!frames.includes(row)) problems.push(`${list}: no frame ${row}`);
    const board = storyboardPath(area);
    if (!existsSync(join(ROOT, board)) || files(board) !== storyboard(area, list, files(list))) {
      problems.push(`${board}: out of date, run pnpm design:storyboard`);
    }
  }
  return problems;
}

function main() {
  const tracked = execFileSync("git", ["ls-files", "--cached", "--others", "--exclude-standard"], {
    cwd: ROOT,
    encoding: "utf8",
  })
    .split("\n")
    .filter(Boolean);
  const docs = tracked.filter((path) => path.startsWith("docs/") && path.endsWith(".md"));
  const cache = new Map();
  const files = (path) => {
    if (!cache.has(path)) cache.set(path, readFileSync(join(ROOT, path), "utf8"));
    return cache.get(path);
  };
  const problems = [
    ...docs.filter((path) => !HISTORY.test(path)).flatMap((path) => checkLinks(path, files(path), files)),
    ...checkIndex(docs, files),
    ...checkStories(docs, files),
    ...checkFrames(tracked, files),
    ...checkChunks(files),
    ...checkAreas(files),
  ];
  for (const problem of problems) console.log(problem);
  console.log(problems.length === 0 ? "Docs are in step." : `${problems.length} to look at.`);
  process.exit(problems.length === 0 ? 0 : 1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
