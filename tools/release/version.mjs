#!/usr/bin/env node
// The one release version. The workspace Cargo.toml holds it, and `set` copies it
// to every other place a build reads one: the Tauri config, each workspace
// package.json, each built-in plugin's manifest, and Cargo.lock. `check` fails
// when a copy, or the tag being built, disagrees. It knows no feature.

import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "../..");
const SOURCE = "Cargo.toml";
const TAURI_CONFIG = "apps/desktop/src-tauri/tauri.conf.json";
const WORKSPACE = "pnpm-workspace.yaml";

const VERSION = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(-rc\.(0|[1-9]\d*))?$/;
const JSON_VERSION = /^( {2}"version":\s*")([^"]*)(")/m;
const TOML_VERSION = /^(version = ")([^"]*)(")/m;

/** True for `X.Y.Z` and `X.Y.Z-rc.N`, the only versions a release uses. */
export const isVersion = (text) => VERSION.test(text);

/** The version a tag names: `v0.2.0` gives `0.2.0`, anything else null. */
export function tagVersion(tag) {
  const version = tag.startsWith("v") ? tag.slice(1) : "";
  return isVersion(version) ? version : null;
}

/** The `[workspace.package]` table of a Cargo.toml, with where it starts and ends. */
function workspaceTable(text) {
  const start = text.indexOf("[workspace.package]");
  if (start < 0) return null;
  const next = text.slice(start + 1).search(/^\[/m);
  return { start, end: next < 0 ? text.length : start + 1 + next };
}

/** The version in one file's text, by its kind, or null. */
export function readVersion(text, kind) {
  if (kind === "cargo") {
    const table = workspaceTable(text);
    return table ? (text.slice(table.start, table.end).match(TOML_VERSION)?.[2] ?? null) : null;
  }
  return text.match(kind === "json" ? JSON_VERSION : TOML_VERSION)?.[2] ?? null;
}

/** The text with its version replaced, by its kind. Throws when it has none. */
export function writeVersion(text, kind, version) {
  if (readVersion(text, kind) === null) throw new Error(`no version to replace in a ${kind} file`);
  if (kind === "cargo") {
    const { start, end } = workspaceTable(text);
    const table = text.slice(start, end).replace(TOML_VERSION, `$1${version}$3`);
    return text.slice(0, start) + table + text.slice(end);
  }
  return text.replace(kind === "json" ? JSON_VERSION : TOML_VERSION, `$1${version}$3`);
}

/** Name and version of each workspace crate in Cargo.lock: the packages with no source. */
export function lockedWorkspace(lock) {
  return lock
    .split("\n[[package]]\n")
    .slice(1)
    .filter((block) => !/^source = /m.test(block))
    .map((block) => ({ name: block.match(/^name = "([^"]*)"/m)[1], version: block.match(/^version = "([^"]*)"/m)[1] }));
}

/** Folders matching a pattern whose `*` segments stand for any folder, relative to the root. */
export function folders(root, pattern) {
  return pattern.split("/").reduce(
    (found, segment) =>
      found.flatMap((dir) => {
        if (segment !== "*") return existsSync(join(root, dir, segment)) ? [dir ? `${dir}/${segment}` : segment] : [];
        return readdirSync(join(root, dir), { withFileTypes: true })
          .filter((entry) => entry.isDirectory())
          .map((entry) => (dir ? `${dir}/${entry.name}` : entry.name));
      }),
    [""],
  );
}

/** The folder patterns pnpm-workspace.yaml lists under `packages:`, such as `apps/*`. */
export function workspaceFolders(text) {
  const block = text.match(/^packages:\n((?:[ \t]+-[^\n]*\n?)+)/m);
  if (!block) throw new Error(`${WORKSPACE} lists no packages`);
  return block[1]
    .split("\n")
    .map((line) => line.replace(/^[ \t]+-[ \t]*/, "").replace(/^["']|["']$/g, "").trim())
    .filter(Boolean);
}

/** Every file that carries a copy of the version, with its kind. Found, not listed. */
export function versionFiles(root = ROOT) {
  const patterns = workspaceFolders(readFileSync(join(root, WORKSPACE), "utf8"));
  const packages = patterns.flatMap((pattern) => folders(root, pattern))
    .map((dir) => `${dir}/package.json`)
    .filter((path) => existsSync(join(root, path)) && readVersion(readFileSync(join(root, path), "utf8"), "json") !== null);
  const manifests = folders(root, "plugins/*")
    .map((dir) => `${dir}/manifest.toml`)
    .filter((path) => existsSync(join(root, path)));
  return [
    { path: TAURI_CONFIG, kind: "json" },
    ...packages.map((path) => ({ path, kind: "json" })),
    ...manifests.map((path) => ({ path, kind: "toml" })),
  ];
}

/** Each disagreement as a sentence, empty when every copy and the tag match. */
export function disagreements(source, copies, locked, tag) {
  const problems = [];
  if (!isVersion(source ?? "")) problems.push(`${SOURCE} has no release version: ${source}`);
  for (const { path, version } of copies) if (version !== source) problems.push(`${path} has ${version}, ${SOURCE} has ${source}`);
  for (const { name, version } of locked) if (version !== source) problems.push(`Cargo.lock has ${name} ${version}, run the version set again`);
  if (tag !== undefined) {
    const wanted = tagVersion(tag);
    if (wanted === null) problems.push(`tag ${tag} is not vX.Y.Z or vX.Y.Z-rc.N`);
    else if (wanted !== source) problems.push(`tag ${tag} names ${wanted}, ${SOURCE} has ${source}`);
  }
  return problems;
}

const read = (path) => readFileSync(join(ROOT, path), "utf8");

function check(tag) {
  const source = readVersion(read(SOURCE), "cargo");
  const copies = versionFiles().map(({ path, kind }) => ({ path, version: readVersion(read(path), kind) }));
  const problems = disagreements(source, copies, lockedWorkspace(read("Cargo.lock")), tag);
  for (const problem of problems) console.log(problem);
  console.log(problems.length === 0 ? `Version ${source} agrees in ${copies.length + 2} files${tag ? ` and tag ${tag}` : ""}.` : "Versions disagree.");
  return problems.length === 0;
}

function set(version) {
  if (!isVersion(version)) {
    console.log(`Use X.Y.Z or X.Y.Z-rc.N, not ${version}.`);
    return false;
  }
  for (const { path, kind } of [{ path: SOURCE, kind: "cargo" }, ...versionFiles()]) {
    writeFileSync(join(ROOT, path), writeVersion(read(path), kind, version));
  }
  // Cargo rewrites the workspace crates' lock entries without touching any other.
  execFileSync("cargo", ["update", "--workspace", "--offline"], { cwd: ROOT, stdio: "inherit" });
  return check();
}

function main() {
  const [command, value] = process.argv.slice(2);
  const ok = command === "set" ? set(value ?? "") : command === "check" || command === undefined ? check(value) : false;
  if (command !== undefined && command !== "set" && command !== "check") console.log("Use: version.mjs set <X.Y.Z> | check [tag]");
  process.exit(ok ? 0 : 1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
