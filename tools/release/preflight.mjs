#!/usr/bin/env node
// The checks before a release, for the `release` skill (D-WF-064).
// `next` lists the versions that may come next, from the tags. `check <version>`
// reports each fact as OK, WARN, or FAIL, and fails when any FAIL is found:
// the tree, main, the tag and its draft, the notes template, the repo secrets,
// the review ledger, and for a stable version, its published pre-release.
// Judgement, such as open release questions, stays with the skill.

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { changelogSection, notesProblems } from "./notes.mjs";
import { isVersion, lockedWorkspace, readVersion, versionFiles, writeVersion } from "./version.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
const SECRETS = ["TAURI_SIGNING_PRIVATE_KEY", "TAURI_SIGNING_PRIVATE_KEY_PASSWORD"];
const VARIABLES = ["UPDATE_PUBLIC_KEY"];
// Paths no build reads, so a stable version may differ from its pre-release in them.
const NOT_BUILT = [/^docs\//, /^\.claude\//, /^\.opencode\//, /^[^/]+\.md$/];

/** A version's parts, or null: `0.2.0-rc.1` gives [0, 2, 0, 1], a final version Infinity last. */
export function parts(version) {
  if (!isVersion(version)) return null;
  const [core, rc] = version.split("-rc.");
  return [...core.split(".").map(Number), rc === undefined ? Infinity : Number(rc)];
}

/** Orders two versions, oldest first, with a pre-release before its final version. */
export function compare(a, b) {
  const [x, y] = [parts(a), parts(b)];
  const at = x.findIndex((value, i) => value !== y[i]);
  return at < 0 ? 0 : x[at] < y[at] ? -1 : 1;
}

/** The newest version among tags such as `v0.1.0-rc.2`, or null. */
export function latestVersion(tags) {
  const versions = tags.filter((tag) => tag.startsWith("v")).map((tag) => tag.slice(1)).filter(isVersion);
  return versions.sort(compare).at(-1) ?? null;
}

/**
 * The versions that may follow the latest tag. A stable version comes only
 * from its own pre-release, so the bump level is chosen when a line's first
 * pre-release starts.
 */
export function nextVersions(latest) {
  if (latest === null) return { preRelease: [{ version: "0.1.0-rc.1", reason: "first pre-release" }], stable: [] };
  const [major, minor, patch, rc] = parts(latest);
  const line = (level, version) => ({ version: `${version}-rc.1`, reason: `new ${level} line` });
  const minorLine = line("minor", `${major}.${minor + 1}.0`);
  const majorLine = line("major", `${major + 1}.0.0`);
  if (rc === Infinity) {
    return { preRelease: [line("patch", `${major}.${minor}.${patch + 1}`), minorLine, majorLine], stable: [] };
  }
  const base = `${major}.${minor}.${patch}`;
  return {
    preRelease: [{ version: `${base}-rc.${rc + 1}`, reason: `next pre-release of ${base}` }, minorLine, majorLine],
    stable: [{ version: base, reason: `promote ${latest}` }],
  };
}

/** Open review findings of severity Critical or High, from the Open table of the ledger's summary page, which has none when nothing is open. */
export function blockingFindings(summary) {
  const open = summary.split(/^## Open \(\d+\)$/m)[1]?.split("\n## ")[0] ?? "";
  return open
    .split("\n")
    .filter((row) => /^\| \[[A-Z0-9]+-\d+\]/.test(row))
    .map((row) => row.split("|").map((cell) => cell.trim()))
    .filter((cells) => ["Critical", "High"].includes(cells[2]))
    .map((cells) => `${cells[1].match(/\[([^\]]+)\]/)[1]} (${cells[2]}, ${cells[3]}): ${cells[4]}`);
}

/** The commit the ledger's summary page says was last reviewed, or null. */
export const lastReviewed = (summary) => summary.match(/^- \*\*Last reviewed:\*\* ([0-9a-f]{7,40})\b/m)?.[1] ?? null;

/** The packages in a Cargo.lock that come from outside the workspace, one line each. */
export function externalPackages(lock) {
  const workspace = new Set(lockedWorkspace(lock).map(({ name }) => name));
  return lock
    .split("\n[[package]]\n")
    .slice(1)
    .filter((block) => !workspace.has(block.match(/^name = "([^"]*)"/m)?.[1]))
    .map((block) => block.trim());
}

/**
 * Each file that changed since a pre-release in a way a stable version may not
 * carry, as a sentence. `changed` holds each path with its text at the
 * pre-release and now (null when absent), and `kinds` the version files by path.
 */
export function changesSince(changed, kinds, rcVersion, version) {
  const problems = [];
  for (const { path, before, after } of changed) {
    if (path === "CHANGELOG.md" || NOT_BUILT.some((pattern) => pattern.test(path))) continue;
    const kind = kinds.get(path);
    if (kind && before !== null && after !== null && writeVersion(before, kind, version) === after) continue;
    if (path === "Cargo.lock" && before !== null && after !== null && externalPackages(before).join("\n") === externalPackages(after).join("\n")) continue;
    problems.push(`${path} changed since v${rcVersion} beyond its version. Release another pre-release first.`);
  }
  return problems;
}

const run = (command, args) => execFileSync(command, args, { cwd: ROOT, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
const tryRun = (command, args) => {
  try {
    return run(command, args);
  } catch {
    return null;
  }
};
const read = (path) => readFileSync(join(ROOT, path), "utf8");
const gitShow = (ref, path) => tryRun("git", ["show", `${ref}:${path}`]);

/** The tags here, after fetching origin's. */
function tags() {
  tryRun("git", ["fetch", "--tags", "--quiet", "origin"]);
  return run("git", ["tag", "--list", "v*"]).split("\n").filter(Boolean);
}

/** The GitHub release for a tag as {isDraft, isPrerelease}, null when there is none, or undefined when gh cannot say. */
function githubRelease(tag) {
  try {
    return JSON.parse(run("gh", ["release", "view", tag, "--json", "isDraft,isPrerelease"]));
  } catch (error) {
    return /release not found/i.test(String(error.stderr)) ? null : undefined;
  }
}

/** The facts about the tree and its branch: clean, and main or a branch from an up-to-date main. */
function treeFacts(report) {
  const dirty = run("git", ["status", "--porcelain"]);
  report(dirty ? "FAIL" : "OK", dirty ? "The tree has uncommitted changes. Commit or stash them." : "The tree is clean.");
  const branch = run("git", ["branch", "--show-current"]);
  tryRun("git", ["fetch", "--quiet", "origin", "main"]);
  const main = tryRun("git", ["rev-parse", "origin/main"]);
  if (main === null) return report("FAIL", "origin/main is unknown. Fetch it.");
  const upToDate = (branch === "main" ? run("git", ["rev-parse", "HEAD"]) : run("git", ["merge-base", "HEAD", "origin/main"])) === main;
  if (branch === "main") report(upToDate ? "OK" : "FAIL", upToDate ? "main matches origin/main." : "main differs from origin/main. Run git pull --ff-only.");
  else report(upToDate ? "OK" : "FAIL", upToDate ? `${branch} starts from the newest origin/main.` : `${branch} does not start from the newest origin/main. Rebase it.`);
}

/** The facts about the version: it may come next, its tag is free, and it has no release or draft. */
function versionFacts(report, version, latest) {
  const next = nextVersions(latest);
  const allowed = [...next.preRelease, ...next.stable].map((candidate) => candidate.version);
  report(allowed.includes(version) ? "OK" : "FAIL", allowed.includes(version) ? `${version} may follow ${latest ?? "no tag"}.` : `${version} may not follow ${latest ?? "no tag"}. Choose one of: ${allowed.join(", ")}.`);
  const tag = `v${version}`;
  const remote = tryRun("git", ["ls-remote", "--tags", "origin", `refs/tags/${tag}`]);
  const taken = run("git", ["tag", "--list", tag]) !== "" || Boolean(remote);
  report(taken ? "FAIL" : "OK", taken ? `The tag ${tag} already exists.` : `The tag ${tag} is free.`);
  const release = githubRelease(tag);
  if (release === undefined) report("FAIL", "gh could not read the releases. Check gh auth status and the network.");
  else report(release ? "FAIL" : "OK", release ? `${tag} already has a ${release.isDraft ? "draft" : "release"}. Delete it first.` : `${tag} has no release or draft.`);
  const current = readVersion(read("Cargo.toml"), "cargo");
  report("OK", current === version ? `The repo already carries ${version}.` : `The repo carries ${current}. The prepare branch sets ${version}.`);
  return current === version;
}

/** The facts about the notes: the version's own section, or Unreleased until the prepare branch writes it. */
function notesFacts(report, version, prepared) {
  const changelog = read("CHANGELOG.md");
  const own = changelogSection(changelog, version);
  const preRelease = version.includes("-");
  if (own === null && prepared && !preRelease) return report("FAIL", `CHANGELOG.md has no ## ${version} (YYYY-MM-DD). Rename Unreleased to it.`);
  const name = own === null ? "Unreleased" : version;
  const section = own ?? changelogSection(changelog, "Unreleased") ?? "";
  const problems = notesProblems(section);
  for (const problem of problems) report("FAIL", `Notes under ## ${name}: ${problem}`);
  if (problems.length === 0) report("OK", `The notes under ## ${name} follow the template.`);
}

/** The facts about the repo's secrets and variables that Sign and stage needs. */
function secretFacts(report) {
  const names = (kind) => tryRun("gh", [kind, "list", "--json", "name", "--jq", ".[].name"]);
  const secrets = names("secret");
  const variables = names("variable");
  if (secrets === null || variables === null) return report("FAIL", "gh could not list the repo secrets and variables.");
  const missing = [...SECRETS.filter((name) => !secrets.split("\n").includes(name)), ...VARIABLES.filter((name) => !variables.split("\n").includes(name))];
  report(missing.length ? "FAIL" : "OK", missing.length ? `The repo lacks ${missing.join(", ")}.` : "The signing secrets and the public key are set.");
}

/** The facts about the review ledger: no open Critical or High finding, and how far the last review is behind. */
function ledgerFacts(report) {
  // The findings are in a file for each pull request, so the kit's page of them all is read, built new here.
  const built = tryRun(join(ROOT, "node_modules/.bin/wf"), ["ledger", "summary"]);
  if (built === null) return report("FAIL", "npx wf ledger summary could not build the page of review findings.");
  const summary = read(".cache/review-summary.md");
  const blocking = blockingFindings(summary);
  for (const finding of blocking) report("FAIL", `Open finding ${finding}.`);
  if (blocking.length === 0) report("OK", "No open Critical or High review finding.");
  const reviewed = lastReviewed(summary);
  const since = reviewed === null ? null : tryRun("git", ["rev-list", "--count", `${reviewed}..HEAD`]);
  if (since === null) report("WARN", "The ledger's last reviewed commit is unknown here.");
  else report(since === "0" ? "OK" : "WARN", since === "0" ? "The review covers HEAD." : `${since} commits since the last review at ${reviewed}.`);
}

/** The facts for a stable version: a published pre-release of it, and nothing built changed since. */
function stableFacts(report, version, allTags) {
  const rcs = allTags.map((tag) => tag.slice(1)).filter((v) => isVersion(v) && v.startsWith(`${version}-rc.`)).sort(compare);
  const rc = rcs.at(-1);
  if (!rc) return report("FAIL", `${version} has no pre-release. Release ${version}-rc.1 first.`);
  const release = githubRelease(`v${rc}`);
  if (!release || release.isDraft) return report("FAIL", `v${rc} is not published. Publish and try it first.`);
  report("OK", `v${rc} is a published pre-release.`);
  const kinds = new Map([["Cargo.toml", "cargo"], ...versionFiles().map(({ path, kind }) => [path, kind])]);
  const changed = run("git", ["diff", "--name-only", `v${rc}`, "HEAD"])
    .split("\n")
    .filter(Boolean)
    .map((path) => ({ path, before: gitShow(`v${rc}`, path), after: gitShow("HEAD", path) }));
  const problems = changesSince(changed, kinds, rc, version);
  for (const problem of problems.slice(0, 10)) report("FAIL", problem);
  if (problems.length > 10) report("FAIL", `And ${problems.length - 10} more files changed since v${rc}.`);
  if (problems.length === 0) report("OK", `Since v${rc}, nothing a build reads changed beyond the version.`);
}

function check(version) {
  let failed = false;
  const report = (level, text) => {
    if (level === "FAIL") failed = true;
    console.log(`${level.padEnd(4)} ${text}`);
  };
  if (!isVersion(version)) {
    console.log(`FAIL Use X.Y.Z or X.Y.Z-rc.N, not ${version}.`);
    return false;
  }
  const allTags = tags();
  treeFacts(report);
  const prepared = versionFacts(report, version, latestVersion(allTags));
  notesFacts(report, version, prepared);
  secretFacts(report);
  ledgerFacts(report);
  if (!version.includes("-")) stableFacts(report, version, allTags);
  console.log(failed ? "Not ready: fix each FAIL." : "Ready, apart from any WARN.");
  return !failed;
}

function next() {
  const latest = latestVersion(tags());
  const { preRelease, stable } = nextVersions(latest);
  console.log(`Latest tag: ${latest ? `v${latest}` : "none"}`);
  console.log("Pre-release:");
  for (const { version, reason } of preRelease) console.log(`  ${version}  (${reason})`);
  console.log("Stable:");
  for (const { version, reason } of stable) console.log(`  ${version}  (${reason})`);
  if (stable.length === 0) console.log("  none: a stable version needs its own pre-release first");
  return true;
}

function main() {
  const [command, value] = process.argv.slice(2);
  const ok = command === "next" ? next() : command === "check" ? check(value ?? "") : false;
  if (command !== "next" && command !== "check") console.log("Use: preflight.mjs next | check <X.Y.Z or X.Y.Z-rc.N>");
  process.exit(ok ? 0 : 1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
