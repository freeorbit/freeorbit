// The one list of screens to check, read from every screens.md. A screen is
// a design frame, or a test scenario with no frame of its own. Each row's
// Reach names the scenario, then app-testing run steps, joined by " › ":
//
//   `downlink-wait-mixed › go #/plugins/downlink/requests › click Brightcart`
//
// "none: <reason>" means nothing reaches it yet. It reads the repo's shape and
// no one feature. See ../SKILL.md.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const REPO = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");

/** Every screens.md: the app's and each plugin's. */
export function screensFiles(repo = REPO) {
  const files = [join(repo, "docs/app/design/screens.md")];
  const plugins = join(repo, "docs/plugins");
  if (existsSync(plugins)) {
    for (const id of readdirSync(plugins).sort()) files.push(join(plugins, id, "design/screens.md"));
  }
  return files.filter((file) => existsSync(file));
}

/**
 * The rows of a screens.md. A table headed "Frame" holds design frames; one
 * headed "Screen" holds scenarios with no frame. Each row gives its name,
 * stories, reach (undefined when the table has no Reach column), and the
 * heading it sits under.
 */
export function parseScreens(text, file = "") {
  const rows = [];
  let columns = null;
  let section = "";
  for (const line of text.split("\n")) {
    section = line.match(/^#{2,3} (.+)$/)?.[1].trim() ?? section;
    if (!line.startsWith("|")) {
      columns = null;
      continue;
    }
    const cells = line
      .split(/(?<!\\)\|/)
      .slice(1, -1)
      .map((cell) => cell.trim());
    if (cells[0] === "Frame" || cells[0] === "Screen") {
      columns = cells;
      continue;
    }
    if (!columns || /^-+$/.test(cells[0])) continue;
    const name = cells[0].match(/^`([^`]+)`/)?.[1];
    if (!name) continue;
    const at = (title) => columns.indexOf(title);
    const stories = (cells[at("Stories")] ?? "").split(",").map((story) => story.trim()).filter(Boolean);
    const reach = at("Reach") >= 0 ? cells[at("Reach")].replace(/^`|`$/g, "") : undefined;
    rows.push({ name, framed: columns[0] === "Frame", stories, reach, file, section });
  }
  return rows;
}

/** Every screen in the repo. */
export function allScreens(repo = REPO) {
  return screensFiles(repo).flatMap((file) => parseScreens(readFileSync(file, "utf8"), file));
}

/** A Reach as its scenario and steps, or null when nothing reaches it. */
export function parseReach(reach) {
  if (!reach || /^none\b/i.test(reach)) return null;
  const [scenario, ...steps] = reach.split("›").map((part) => part.trim()).filter(Boolean);
  return { scenario, steps };
}

/** Where a screen opens, as "plugin|part" or an app route such as "#/settings", from its first `go`. */
export function placeOf(reach) {
  const go = reach?.steps.find((step) => step.startsWith("go "))?.slice(3).trim();
  if (!go) return null;
  const part = go.match(/^#\/plugins\/([^/?]+)\/([^/?]+)/);
  if (part) return `${part[1]}|${part[2]}`;
  const plugin = go.match(/^#\/plugins\/([^/?]+)$/);
  if (plugin) return `${plugin[1]}|overview`;
  return go;
}

/** The stories of a chunk, from its row in the build order or the done list. */
export function chunkStories(chunk, texts) {
  for (const text of texts) {
    for (const line of text.split("\n")) {
      if (line.startsWith(`| ${chunk}. `)) return line.split("|")[2].split(",").map((story) => story.trim()).filter(Boolean);
    }
  }
  return null;
}

/**
 * What the list is missing: a row with no Reach, a Reach naming no scenario,
 * and a scenario no row reaches. Each is one line for a person to fix.
 */
export function coverage(screens, scenarios) {
  const problems = [];
  const reached = new Set();
  for (const screen of screens) {
    const where = screen.file ? `${screen.file.replace(`${REPO}/`, "")}: ` : "";
    if (screen.reach === undefined || screen.reach === "") {
      problems.push(`${where}${screen.name} has no Reach`);
      continue;
    }
    const reach = parseReach(screen.reach);
    if (!reach) continue;
    if (!scenarios.includes(reach.scenario)) problems.push(`${where}${screen.name} names no scenario called ${reach.scenario}`);
    reached.add(reach.scenario);
  }
  for (const scenario of scenarios) {
    if (!reached.has(scenario)) problems.push(`scenario ${scenario} is on no screen row; add it under "Screens with no frame"`);
  }
  return problems;
}
