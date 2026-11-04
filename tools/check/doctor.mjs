#!/usr/bin/env node
// What this computer has of the list in docs/workflow/tools.md. It reads that
// table, so the list has one home. It fails only for a required tool. It also
// says when this clone does not run the branch hooks.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { delimiter, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
const LIST = "docs/workflow/tools.md";
const HOOKS = "tools/git/hooks";
const ROW = /^\| `([\w.+-]+)` \| (.+?) \| (required|review|optional) \| (all|linux) \|/gm;

/** The tools in the list's table. */
export function toolRows(text) {
  return [...text.matchAll(ROW)].map(([, name, use, need, runsOn]) => ({ name, use, need, runsOn }));
}

/** True when a command is on this path. */
export function onPath(name, path, extensions = [""]) {
  const folders = path.split(delimiter).filter(Boolean);
  return folders.some((folder) => extensions.some((ending) => existsSync(join(folder, name + ending))));
}

/** The lines to print for each missing tool, and whether a required one is. */
export function report(rows, has, platform) {
  const missing = rows.filter((row) => (row.runsOn === "all" || row.runsOn === platform) && !has(row.name));
  const lines = missing.map((row) => `missing ${row.need}: ${row.name}. ${row.use}`);
  return { lines, failed: missing.some((row) => row.need === "required") };
}

/** A line when git does not run the branch hooks, or "". */
export function hooksLine(hooksPath) {
  return hooksPath === HOOKS ? "" : `branch hooks off: run git config core.hooksPath ${HOOKS}. See docs/workflow/branches.md.`;
}

function main() {
  const rows = toolRows(readFileSync(join(ROOT, LIST), "utf8"));
  if (rows.length === 0) throw new Error(`no tools found in ${LIST}`);
  const extensions = process.platform === "win32" ? ["", ...(process.env.PATHEXT ?? "").split(";")] : [""];
  const { lines, failed } = report(rows, (name) => onPath(name, process.env.PATH ?? "", extensions), process.platform);
  let hooksPath = "";
  try {
    hooksPath = execFileSync("git", ["config", "core.hooksPath"], { cwd: ROOT, encoding: "utf8" }).trim();
  } catch {
    // Not set.
  }
  const hooks = hooksLine(hooksPath);
  for (const line of hooks ? [...lines, hooks] : lines) console.log(line);
  console.log(lines.length === 0 ? `All ${rows.length} tools found.` : `How to install them is in ${LIST}.`);
  process.exit(failed ? 1 : 0);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
