#!/usr/bin/env node
// Commits and pushes a checkout of the site repo, freeorbit/freeorbit.github.io.
// Both site.yml (the pages) and publish.yml (app/latest.json) push to its one
// branch, so a push that loses the race rebases on the other and tries again.
//
//   node tools/site/push.mjs <site repo checkout> <commit message> [path ...]
//
// With paths, only those are committed; with none, every change is.

import { execFileSync } from "node:child_process";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const TRIES = 3;
const BOT = ["github-actions[bot]", "41898282+github-actions[bot]@users.noreply.github.com"];

/** Commits `paths` (or everything) in `dir` and pushes, rebasing and retrying up
 *  to TRIES times. Returns "unchanged" or "pushed"; throws when every try fails. */
export function push(dir, message, paths = [], git = defaultGit) {
  const run = (...args) => git(dir, args);
  run("config", "user.name", BOT[0]);
  run("config", "user.email", BOT[1]);
  run("add", ...(paths.length ? ["--", ...paths] : ["-A"]));
  try {
    run("diff", "--cached", "--quiet");
    return "unchanged";
  } catch {
    // Something is staged.
  }
  run("commit", "-q", "-m", message);
  for (let attempt = 1; ; attempt++) {
    try {
      run("push", "-q");
      return "pushed";
    } catch (err) {
      if (attempt >= TRIES) throw err;
      run("pull", "-q", "--rebase");
    }
  }
}

function defaultGit(dir, args) {
  execFileSync("git", ["-C", dir, ...args], { stdio: ["ignore", "inherit", "inherit"] });
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [dir, message, ...paths] = process.argv.slice(2);
  if (!dir || !message) {
    console.error("usage: node tools/site/push.mjs <site repo checkout> <commit message> [path ...]");
    process.exit(2);
  }
  try {
    const done = push(resolve(dir), message, paths);
    console.log(
      done === "unchanged"
        ? "Nothing to push: the site repo already holds this."
        : "Pushed. freeorbit.org serves it once Pages rebuilds.",
    );
  } catch (err) {
    console.error(`site push: ${err.message}`);
    process.exit(1);
  }
}
