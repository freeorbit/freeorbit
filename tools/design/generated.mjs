// A generated file that is committed, such as kit.css or pieces.html: write
// it, or with --check say whether the file on disk is what the build gives
// now. One routine, so every generated file is checked the same way.

import { readFileSync, writeFileSync } from "node:fs";

/** How the file on disk stands against what the build gives: "current", "stale", or "missing". */
export function standing(path, built) {
  let now;
  try {
    now = readFileSync(path, "utf8");
  } catch {
    return "missing";
  }
  return now === built ? "current" : "stale";
}

/**
 * Writes `built` to `path`, or with `check` only compares. Returns whether it
 * is in step and the line to print. `name` is the path as a person reads it,
 * and `command` is what brings the file back in step.
 */
export function writeOrCheck({ path, built, check, name, command }) {
  if (!check) {
    writeFileSync(path, built);
    return { ok: true, line: `Wrote ${name}.` };
  }
  const found = standing(path, built);
  if (found === "current") return { ok: true, line: `${name} is in step.` };
  const what = found === "missing" ? "is missing" : "is out of date";
  return { ok: false, line: `${name} ${what}. Run ${command} and commit it.` };
}
