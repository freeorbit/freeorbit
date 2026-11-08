#!/usr/bin/env node
// Facts about the docs that nobody checks by hand: links that lead nowhere,
// a doc missing from the index, story IDs no story file defines, frames missing
// from their screen list or storyboard, a chunk whose status does not match its
// place, an area's step that does not start with a status word, and a
// paragraph or bullet too long to read at a glance.
// It reads the docs' shape and knows no feature.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { sectionFolder } from "../design/frameFiles.mjs";
import { frames as framesIn, screenLists, storyboard, storyboardPath } from "../design/storyboard.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
const INDEX = "docs/README.md";
// Research and past findings quote what was true then.
const HISTORY = /^docs\/(research\/|log\/review-findings|log\/decisions|log\/efficiency-log)/;
const STORY_FILES = /^docs\/(app|plugins\/[^/]+)\/user-stories\.md$/;
const BUILD_ORDER = "docs/log/build-order.md";
const CHUNKS_DONE = "docs/log/chunks-done.md";
const CHUNK_GROUPS = ["In progress", "Waiting", "Not started"];
const STEP_WORDS = ["Done", "Waiting on Ken", "In progress", "Not started"];
// Words in one paragraph or bullet, as writing-docs.md says.
export const BLOCK_WORDS = 60;
// Docs and prompts held to the limit. Logs are entries, and research and frames are raw.
const HELD = /^(AGENTS\.md|\.claude\/(skills\/[^/]+\/SKILL|agents\/[^/]+)\.md|docs\/(?!log\/|research\/|design\/(frames|review)\/).+\.md)$/;
// Docs written before the limit. One leaves the list when it is tightened, and none joins it.
export const LOOSE = [
  ".claude/agents/code-reviewer.md",
  ".claude/skills/app-testing/SKILL.md",
  ".claude/skills/design-frames/SKILL.md",
  ".claude/skills/design-test-data/SKILL.md",
  "docs/app/user-stories.md",
  "docs/design/design-system.md",
  "docs/design/frames.md",
  "docs/plugins/downlink/overview.md",
  "docs/plugins/uplink/catalog-tool.md",
  "docs/plugins/uplink/test-data/assistant.md",
  "docs/plugins/uplink/test-data/catalog.md",
  "docs/plugins/uplink/test-data/checklist.md",
  "docs/plugins/uplink/test-data/core.md",
  "docs/plugins/uplink/test-data/formats.md",
  "docs/plugins/uplink/test-data/forwarding.md",
  "docs/plugins/uplink/test-data/guides.md",
  "docs/plugins/uplink/test-data/provider.md",
  "docs/plugins/uplink/user-flows.md",
  "docs/plugins/uplink/user-stories.md",
  "docs/workflow/four-steps.md",
];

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

/** Paragraphs and bullets over a word limit, with the line each starts on. Code, tables, headings, and frontmatter do not count. */
export function longBlocks(text, limit = BLOCK_WORDS) {
  const long = [];
  let block = null;
  let fenced = false;
  const close = () => {
    if (block && block.words > limit) long.push(block);
    block = null;
  };
  const lines = text.replace(/^---\n[\s\S]*?\n---\n/, (front) => "\n".repeat(front.split("\n").length - 1)).split("\n");
  lines.forEach((line, i) => {
    if (/^\s*(```|~~~)/.test(line)) fenced = !fenced;
    const words = line.split(/\s+/).filter(Boolean).length;
    if (fenced || /^\s*(```|~~~|#|\||<|>)/.test(line) || !line.trim()) close();
    else if (/^\s*([-*+]|\d+\.)\s/.test(line)) {
      close();
      block = { line: i + 1, words };
    } else if (block) block.words += words;
    else block = { line: i + 1, words };
  });
  close();
  return long;
}

/** Each chunk row in a text: its name, the heading above it, its status, and its stories cell. */
export function chunkRows(text) {
  const rows = [];
  let group = "";
  let column = -1;
  let storiesColumn = -1;
  for (const line of text.split("\n")) {
    group = line.match(/^#{2,3}\s+(.+)$/)?.[1] ?? group;
    const cells = line.split("|").map((cell) => cell.trim());
    if (!line.startsWith("|")) column = -1;
    else if (cells[1] === "Chunk") {
      column = cells.indexOf("Status");
      storiesColumn = cells.indexOf("Stories");
    } else if (column > 0 && !/^-+$/.test(cells[1]))
      rows.push({ chunk: cells[1], group, status: cells[column], stories: cells[storiesColumn] ?? "" });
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

/** Story IDs a Build cell names that no chunk row, open or done, lists. */
function checkBuildStories(files) {
  const chunked = new Set(
    [BUILD_ORDER, CHUNKS_DONE].flatMap((path) => chunkRows(files(path)).flatMap((row) => [...storyIds(row.stories)])),
  );
  return areaRows(files(BUILD_ORDER)).flatMap((row) =>
    [...storyIds(row.steps.Build ?? "")]
      .filter((id) => !chunked.has(id))
      .map((id) => `${BUILD_ORDER}: ${row.area} Build names ${id}, which no chunk row lists`),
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
  const stray = strayRows(files(CHUNKS_DONE)).map((line) => `${CHUNKS_DONE}: a row outside the chunk table: ${line.slice(0, 60)}`);
  return [...open, ...done, ...stray];
}

/** Table rows that sit under no `| Chunk |` header, so chunkRows cannot see them. */
export function strayRows(text) {
  const stray = [];
  let inTable = false;
  for (const line of text.split("\n")) {
    if (!line.startsWith("|")) inTable = false;
    else if (/^\|\s*Chunk\s*\|/.test(line)) inTable = true;
    else if (!inTable) stray.push(line);
  }
  return stray;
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

// Where a date says when something was written, so one after today is a slip.
// Plugin docs and test data hold future dates on purpose, as sample data.
const WRITTEN = /^docs\/(log|workflow)\//;

/** Each date in a text later than `today` (YYYY-MM-DD), as `{ line, date }`. */
export function futureDates(text, today) {
  return text.split("\n").flatMap((row, index) =>
    [...row.matchAll(/\b(\d{4}-\d{2}-\d{2})\b/g)]
      .filter((match) => match[1] > today)
      .map((match) => ({ line: index + 1, date: match[1] })),
  );
}

/** Dates after today in the logs and workflow docs. */
function checkDates(docs, files, today) {
  return docs
    .filter((path) => WRITTEN.test(path))
    .flatMap((path) =>
      futureDates(files(path), today).map((hit) => `${path}:${hit.line}: ${hit.date} is after today, ${today}`),
    );
}

/** A doc the index leaves out. */
function checkIndex(docs, files) {
  const listed = links(files(INDEX)).map((target) => relative(ROOT, resolve(ROOT, "docs", target.split("#")[0])));
  const known = new Set(listed);
  return docs
    .filter((path) => path !== INDEX && !HISTORY.test(path) && !known.has(path) && !/\/design\/(frames|review)\//.test(path))
    .map((path) => `${INDEX}: no row for ${path}`);
}

/** Paragraphs and bullets over the limit in each held doc. */
function checkBlocks(tracked, files) {
  return tracked
    .filter((path) => HELD.test(path) && !LOOSE.includes(path) && !HISTORY.test(path))
    .flatMap((path) =>
      longBlocks(files(path)).map((block) => `${path}:${block.line}: ${block.words} words in one block, over ${BLOCK_WORDS}`),
    );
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
    const paths = tracked.filter((path) => path.startsWith(`docs/design/frames/${area}/`) && path.endsWith(".html"));
    const frames = paths.map((path) => path.split("/").pop().replace(".html", ""));
    // Only Frame tables name frames; a "Screen" table lists test states with no frame.
    const listed = framesIn(files(list));
    const rows = listed.map((row) => row.frame);
    // A frame and its picture sit in the folder of their screen-list section.
    for (const row of listed) {
      const folder = `docs/design/frames/${area}/${sectionFolder(row.section)}/`;
      const path = paths.find((each) => each.endsWith(`/${row.frame}.html`));
      if (path && !path.startsWith(folder)) problems.push(`${path}: belongs in ${folder}, under its section "${row.section}"`);
      const png = `docs/design/review/${area}/${sectionFolder(row.section)}/${row.frame}.png`;
      if (path && !tracked.includes(png)) problems.push(`${png}: missing, run python3 tools/design/render.py ${row.frame}`);
    }
    for (const frame of frames) if (!rows.includes(frame)) problems.push(`${list}: no row for ${frame}`);
    for (const row of rows) if (!frames.includes(row)) problems.push(`${list}: no frame ${row}`);
    const board = storyboardPath(area);
    if (!existsSync(join(ROOT, board)) || files(board) !== storyboard(area, list, files(list))) {
      problems.push(`${board}: out of date, run pnpm design:storyboard`);
    }
  }
  return problems;
}

/** Today in this computer's time zone, as YYYY-MM-DD. */
function localToday() {
  const now = new Date();
  return new Date(now.getTime() - now.getTimezoneOffset() * 60000).toISOString().slice(0, 10);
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
    ...checkBuildStories(files),
    ...checkBlocks(tracked, files),
    ...checkDates(docs, files, localToday()),
  ];
  for (const problem of problems) console.log(problem);
  console.log(problems.length === 0 ? "Docs are in step." : `${problems.length} to look at.`);
  process.exit(problems.length === 0 ? 0 : 1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
