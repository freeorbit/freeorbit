#!/usr/bin/env node
// Where the work stands, and how the docs are growing, as facts for a person or
// a model to judge. Status comes from the logs' shape, so no one reads a log to
// find it. Growth names what costs tokens: what every session loads, large
// docs, repeated headings, a prompt that tells an agent to read a large doc,
// and docs still waiting to be tightened.
// It reads the docs' shape and knows no feature.

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { parseScreens, reachCounts, reachLine } from "../../.claude/skills/screen-review/scripts/screenList.mjs";
import { screenLists } from "../design/storyboard.mjs";
import { areaRows, chunkRows, LOOSE, longBlocks } from "./doc-check.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
const BUILD_ORDER = "docs/log/build-order.md";
const OPEN_QUESTIONS = "docs/log/open-questions.md";
const CHUNKS_DONE = "docs/log/chunks-done.md";
const LEDGER = "docs/log/review-findings.md";
const CLOSED = "docs/log/review-findings-closed.md";
const EFFICIENCY = "docs/workflow/efficiency.md";
// The efficiency check falls due after this many chunks.
const CHECK_EVERY = 5;
const ALWAYS = ["AGENTS.md"];
const PROMPTS = /^(AGENTS\.md|\.claude\/(skills\/[^/]+\/SKILL|agents\/[^/]+)\.md)$/;
// A doc this large costs about 4,000 tokens to read whole.
const LARGE = 15_000;
const SKILL_LARGE = 10_000;

/** Rough tokens for a byte count. */
export const tokens = (bytes) => Math.round(bytes / 4);

/** The frontmatter between the first two `---` lines, or "". */
export function frontmatter(text) {
  return text.match(/^---\n([\s\S]*?)\n---\n/)?.[1] ?? "";
}

/** The body under a heading, up to the next heading at its level or above. */
export function section(text, heading) {
  const level = heading.match(/^#+/)[0].length;
  const lines = text.split("\n");
  const start = lines.indexOf(heading);
  if (start < 0) return "";
  const end = lines.findIndex((line, i) => i > start && new RegExp(`^#{1,${level}} `).test(line));
  return lines.slice(start + 1, end < 0 ? undefined : end).join("\n");
}

/** Summary rows of a findings table: `| [ID](...) |`. */
export const findingRows = (text) => text.split("\n").filter((line) => line.startsWith("| ["));

/** Open questions per `##` heading, counted by top-level bullets. */
export function openQuestions(text) {
  return [...text.matchAll(/^## (.+)\n([\s\S]*?)(?=^## |(?![\s\S]))/gm)]
    .map((match) => ({ heading: match[1], count: (match[2].match(/^- /gm) ?? []).length }))
    .filter((group) => group.count > 0);
}

/** The last efficiency check's date, and the chunks built after it. */
export function efficiencyDue(efficiency, done) {
  const last = [...section(efficiency, "## Check").matchAll(/^\| (\d{4}-\d\d-\d\d) \|/gm)].at(-1)?.[1] ?? "";
  const since = done.filter((row) => (row.match(/Built (\d{4}-\d\d-\d\d)/)?.[1] ?? "") > last).length;
  return { last: last || "never", since, due: since >= CHECK_EVERY };
}

/** Headings that appear twice at the same level in one file, outside code. */
export function repeatedHeadings(text) {
  const plain = text.replace(/```[\s\S]*?```/g, "");
  const seen = new Map();
  for (const match of plain.matchAll(/^(#{1,3}) (.+)$/gm)) seen.set(match[0], (seen.get(match[0]) ?? 0) + 1);
  return [...seen].filter(([, count]) => count > 1).map(([heading]) => heading);
}

/** Sentences in a prompt that say to read a named large doc, with no search in them. */
export function wholeReads(text, large) {
  return text
    .split(/(?<=\.)\s+|\n/)
    .filter((line) => /\bread\b(?!-)/i.test(line) && !/\b(search|grep|never read|range|section|row)\b/i.test(line))
    .flatMap((line) => large.filter((path) => line.includes(path.split("/").pop())).map((path) => ({ line, path })));
}

function status(tracked, files) {
  const out = ["Status"];
  for (const row of areaRows(files(BUILD_ORDER))) {
    out.push(`  ${row.area}: ${Object.entries(row.steps).map(([step, cell]) => `${step} ${cell}`).join("; ")}`);
  }
  const rows = chunkRows(files(BUILD_ORDER));
  for (const group of ["In progress", "Waiting"]) {
    const names = rows.filter((row) => row.group === group).map((row) => row.chunk);
    out.push(`  ${group}: ${names.join("; ") || "none"}`);
  }
  const next = rows.find((row) => row.group === "Not started");
  out.push(`  Next not started: ${next?.chunk ?? "none"}`);
  const done = chunkRows(files(CHUNKS_DONE));
  out.push(`  Last done: ${done.at(-1)?.chunk ?? "none"} (${done.length} done)`);
  // Unreached frames are a debt each open chunk owns, so it shows at every chunk start.
  const screens = screenLists(tracked).flatMap(([, path]) => parseScreens(files(path), path));
  if (screens.length) out.push(`  Screens: ${reachLine(reachCounts(screens))}`);
  const check = efficiencyDue(files(EFFICIENCY), files(CHUNKS_DONE).split("\n").filter((line) => line.startsWith("| ")));
  out.push(`  Efficiency check: last ${check.last}, ${check.since} chunks built since${check.due ? ", due" : ""}`);
  const ledger = files(LEDGER);
  for (const name of ["Last reviewed", "Deep reviewed", "Deferred"]) {
    out.push(`  ${ledger.match(new RegExp(`^${name}: .*$`, "m"))?.[0] ?? `${name}: missing`}`);
  }
  const groups = ["### Open", "### Fixed, waiting for review"].map((h) => findingRows(section(ledger, h)).length);
  const closed = findingRows(section(files(CLOSED), "## Summary")).length;
  out.push(`  Findings: ${groups[0]} open, ${groups[1]} fixed waiting for review, ${closed} closed`);
  const proposed = findingRows(section(ledger, "### Open")).filter((row) => row.includes("| proposed |")).length;
  if (proposed) out.push(`  Findings waiting for Ken's verdict: ${proposed}`);
  out.push("  Open questions:");
  for (const group of openQuestions(files(OPEN_QUESTIONS))) out.push(`    ${group.count}  ${group.heading}`);
  return out;
}

function growth(tracked, files) {
  const out = ["Growth"];
  const size = (path) => Buffer.byteLength(files(path));
  const skills = tracked.filter((path) => /^\.claude\/(skills\/[^/]+\/SKILL|agents\/[^/]+)\.md$/.test(path));
  const always = ALWAYS.reduce((sum, path) => sum + size(path), 0);
  const described = skills.reduce((sum, path) => sum + Buffer.byteLength(frontmatter(files(path))), 0);
  out.push(`  Always loaded: ~${tokens(always + described)} tokens (AGENTS.md ${always} B, skill and agent frontmatter ${described} B)`);
  for (const path of skills.filter((p) => size(p) > SKILL_LARGE)) out.push(`  Large prompt: ${path} ${size(path)} B, ~${tokens(size(path))} tokens`);
  const docs = tracked.filter((path) => path.startsWith("docs/") && !path.startsWith("docs/research/") && path.endsWith(".md"));
  const large = docs.filter((path) => size(path) > LARGE).sort((a, b) => size(b) - size(a));
  for (const path of large) out.push(`  Large doc: ${path} ${size(path)} B, ~${tokens(size(path))} tokens to read whole`);
  for (const path of docs) for (const heading of repeatedHeadings(files(path))) out.push(`  Repeated heading: ${path} "${heading}"`);
  for (const path of tracked.filter((p) => PROMPTS.test(p))) {
    for (const hit of wholeReads(files(path), large)) out.push(`  Read with no search: ${path} names ${hit.path}: "${hit.line.trim().slice(0, 120)}"`);
  }
  for (const path of LOOSE) {
    const count = longBlocks(files(path)).length;
    out.push(`  Loose doc: ${path} ${count ? `has ${count} long blocks` : "has none, take it off LOOSE"}`);
  }
  return out;
}

function main() {
  const tracked = execFileSync("git", ["ls-files", "--cached", "--others", "--exclude-standard"], { cwd: ROOT, encoding: "utf8" })
    .split("\n")
    .filter(Boolean);
  const cache = new Map();
  const files = (path) => {
    if (!cache.has(path)) cache.set(path, readFileSync(join(ROOT, path), "utf8"));
    return cache.get(path);
  };
  const which = process.argv[2];
  const parts = which === "status" ? [status] : which === "growth" ? [growth] : [status, growth];
  console.log(parts.flatMap((part) => part(tracked, files)).join("\n"));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
