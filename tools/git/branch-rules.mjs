#!/usr/bin/env node
// The branch rules in docs/workflow/branches.md, for the git hooks: nothing is
// committed or pushed to main or a release line, and a pushed branch is named
// <area>/<slug>. The areas are the commit skill's, plus each plugin folder in
// plugins/ or docs/plugins/, so a new plugin needs no change here, even in its
// Steps 1 to 3, before it has code.

import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
const AREAS = ["app", "release", "design", "testdata", "workflow"];
const SLUG_LENGTH = 40;

/** The areas a branch may start with: the fixed ones and every plugin id. */
export function areas(pluginIds) {
  return [...AREAS, ...pluginIds];
}

/** True for a branch nothing is committed or pushed to directly: main, or a release/X.Y line. */
export function isProtected(branch) {
  return branch === "main" || /^release\/\d+\.\d+$/.test(branch);
}

/** Why a branch name breaks the rules, or "" when it keeps them. */
export function nameProblem(branch, known) {
  if (isProtected(branch)) return "";
  const [area, slug, ...rest] = branch.split("/");
  if (rest.length || slug === undefined) return `"${branch}" is not <area>/<slug>, such as workflow/branch-rules.`;
  if (!known.includes(area)) return `"${area}" is not an area. Use one of: ${known.join(", ")}.`;
  if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(slug)) return `"${slug}" is not lowercase words joined by hyphens.`;
  if (slug.length > SLUG_LENGTH) return `"${slug}" is longer than ${SLUG_LENGTH} characters.`;
  return "";
}

/** The problems with a push, from the lines git gives pre-push: `<local ref> <sha> <remote ref> <sha>`. */
export function pushProblems(lines, known) {
  return lines
    .map((line) => line.split(" ")[2] ?? "")
    .filter((ref) => ref.startsWith("refs/heads/"))
    .map((ref) => ref.slice("refs/heads/".length))
    .map((branch) =>
      isProtected(branch) ? `${branch} takes changes only through a pull request.` : nameProblem(branch, known),
    )
    .filter(Boolean);
}

/** Each plugin id under `root`: a folder in plugins/ or in docs/plugins/. */
export function pluginIds(root = ROOT) {
  const folders = (path) => {
    try {
      return readdirSync(join(root, path), { withFileTypes: true })
        .filter((entry) => entry.isDirectory())
        .map((entry) => entry.name);
    } catch {
      return [];
    }
  };
  return [...new Set([...folders("plugins"), ...folders("docs/plugins")])].sort();
}

function refuse(problems) {
  for (const problem of problems) console.error(`Branch rules: ${problem}`);
  console.error("See docs/workflow/branches.md.");
  process.exit(1);
}

function main() {
  const hook = process.argv[2];
  if (hook === "pre-commit") {
    const branch = execFileSync("git", ["branch", "--show-current"], { encoding: "utf8" }).trim();
    if (isProtected(branch)) refuse([`do not commit on ${branch}. Start a branch: git switch -c <area>/<slug>.`]);
  } else if (hook === "pre-push") {
    const input = readFileSync(0, "utf8");
    const problems = pushProblems(input.split("\n").filter(Boolean), areas(pluginIds()));
    if (problems.length) refuse(problems);
  } else {
    console.error("Usage: branch-rules.mjs pre-commit | pre-push");
    process.exit(2);
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
