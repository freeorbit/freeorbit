// Updates the workflow kit to its latest tag, or the one named:
// `pnpm kit:bump [vX.Y.Z]`. It pins the tag in package.json and in
// .claude/settings.json's marketplace, installs, syncs the docs and OpenCode,
// updates Claude Code's kit plugins, and runs wf doctor and the doc checks.
// `claude plugin` rewrites .claude/settings.json in its own key order, so the
// file is put back as it was, with only the new ref. On main it starts a
// workflow/kit-vX-Y-Z branch first. It commits nothing: it ends with each
// version's heading from the kit's CHANGELOG, and every "To upgrade" line,
// for a person to judge.

import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const KIT = "freeorbit-workflow";
const TAG = /^v(\d+)\.(\d+)\.(\d+)$/;

/** The version numbers of a vX.Y.Z tag, or null for any other name. */
export function parseTag(tag) {
  const m = TAG.exec(tag);
  return m ? m.slice(1).map(Number) : null;
}

/** Negative, zero, or positive as tag a is before, equal to, or after b. */
export function compareTags(a, b) {
  const [x, y] = [parseTag(a), parseTag(b)];
  for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] - y[i];
  return 0;
}

/** The vX.Y.Z tags in `git ls-remote --tags` output, oldest first. */
export function releaseTags(lsRemote) {
  const tags = lsRemote
    .split("\n")
    .map((line) => line.split("\t")[1]?.replace("refs/tags/", ""))
    .filter((tag) => tag && parseTag(tag));
  return [...new Set(tags)].sort(compareTags);
}

/** The kit's repo and tag from package.json's `github:owner/repo#tag` pin. */
export function readPin(packageJson) {
  const spec = JSON.parse(packageJson).devDependencies?.[KIT] ?? "";
  const m = /^github:([^#]+)#(v[\d.]+)$/.exec(spec);
  if (!m) throw new Error(`package.json pins ${KIT} as "${spec}", not github:owner/repo#vX.Y.Z`);
  return { repo: m[1], tag: m[2] };
}

/** package.json's text with the kit pinned at `to`, nothing else changed. */
export function pinPackageJson(text, repo, from, to) {
  const old = `"${KIT}": "github:${repo}#${from}"`;
  if (!text.includes(old)) throw new Error(`package.json has no ${old}`);
  return text.replace(old, `"${KIT}": "github:${repo}#${to}"`);
}

/**
 * .claude/settings.json's text with the kit's marketplace ref at `to`, and
 * the enabled plugins from that marketplace. The text is edited in place, so
 * key order and spacing stay.
 */
export function pinSettings(text, repo, to) {
  const settings = JSON.parse(text);
  const name = Object.entries(settings.extraKnownMarketplaces ?? {}).find(([, m]) => m.source?.repo === repo)?.[0];
  if (!name) throw new Error(`.claude/settings.json has no marketplace for ${repo}`);
  const ref = new RegExp(`("repo":\\s*"${repo.replace("/", "\\/")}",\\s*"ref":\\s*")v[\\d.]+(")`);
  if (!ref.test(text)) throw new Error(`.claude/settings.json's ${name} marketplace has no ref after its repo`);
  const plugins = Object.keys(settings.enabledPlugins ?? {}).filter((p) => p.endsWith(`@${name}`));
  return { text: text.replace(ref, `$1${to}$2`), marketplace: name, plugins };
}

/** A workflow/kit-vX-Y-Z branch name, as the branch rules allow no dots. */
export function branchName(tag) {
  return `workflow/kit-${tag.replaceAll(".", "-")}`;
}

/**
 * From the kit's CHANGELOG, each version after `from` up to `to`: its
 * heading, and the lines that say what a project does to upgrade.
 */
export function changesBetween(changelog, from, to) {
  const out = [];
  let current = null;
  for (const line of changelog.split("\n")) {
    const heading = /^## (v[\d.]+)\b/.exec(line);
    if (heading) {
      const tag = heading[1];
      const inRange = parseTag(tag) && compareTags(tag, from) > 0 && compareTags(tag, to) <= 0;
      current = inRange ? { heading: line.slice(3), upgrade: [] } : null;
      if (current) out.push(current);
    } else if (current && /\*\*To upgrade/i.test(line)) {
      current.upgrade.push(line.replace(/^\s*-\s*/, ""));
    }
  }
  return out;
}

/**
 * Run `step`, and if it throws, put each file back as it was, so a re-run
 * starts from the old tag instead of finding nothing to do (ERR-090).
 */
export function restoreOnFailure(paths, { read, write }, from, step) {
  const before = paths.map((path) => [path, read(path)]);
  try {
    step();
  } catch (err) {
    for (const [path, text] of before) write(path, text);
    throw new Error(
      `${err.message}\n${paths.join(", ")} are back at ${from}. ` +
        `Run pnpm install to restore node_modules, fix the cause, then run this again.`,
    );
  }
}

function run(cmd, args, { capture = false, allowFail = false } = {}) {
  const r = spawnSync(cmd, args, { encoding: "utf8", stdio: capture ? "pipe" : "inherit" });
  if (r.error?.code === "ENOENT") return { ok: false, missing: true, out: "" };
  const ok = r.status === 0;
  if (!ok && !allowFail) throw new Error(`${cmd} ${args.join(" ")} failed${capture ? `:\n${r.stderr}` : ""}`);
  return { ok, out: r.stdout ?? "" };
}

function main() {
  const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
  process.chdir(root);
  const pkgPath = "package.json";
  const settingsPath = ".claude/settings.json";
  const { repo, tag: from } = readPin(readFileSync(pkgPath, "utf8"));

  const asked = process.argv[2];
  if (asked && !parseTag(asked)) throw new Error(`"${asked}" is not a vX.Y.Z tag`);
  const tags = releaseTags(run("git", ["ls-remote", "--tags", `https://github.com/${repo}`], { capture: true }).out);
  const to = asked ?? tags.at(-1);
  if (!to) throw new Error(`${repo} has no vX.Y.Z tag`);
  if (!tags.includes(to)) throw new Error(`${repo} has no tag ${to}`);
  if (compareTags(to, from) <= 0) {
    console.log(`The kit is at ${from}; ${asked ? "that is not newer" : "it is the latest"}. Nothing to do.`);
    return;
  }
  console.log(`Updating the kit from ${from} to ${to}.`);

  const branch = run("git", ["branch", "--show-current"], { capture: true }).out.trim();
  if (branch === "main") {
    run("git", ["switch", "-c", branchName(to)]);
  }

  // The pin goes in before the install, which reads it (ERR-090).
  const lockPath = "pnpm-lock.yaml";
  const wf = join("node_modules", ".bin", "wf");
  let pinned;
  restoreOnFailure([pkgPath, settingsPath, lockPath], { read: (p) => readFileSync(p, "utf8"), write: writeFileSync }, from, () => {
    writeFileSync(pkgPath, pinPackageJson(readFileSync(pkgPath, "utf8"), repo, from, to));
    pinned = pinSettings(readFileSync(settingsPath, "utf8"), repo, to);
    writeFileSync(settingsPath, pinned.text);
    run("pnpm", ["install"]);
    run(wf, ["docs", "sync"]);
    run(wf, ["ai:sync"]);
  });

  const pluginCmds = [
    ["plugin", "marketplace", "add", `${repo}#${to}`, "--scope", "project"],
    ...pinned.plugins.map((p) => ["plugin", "update", p, "--scope", "project"]),
  ];
  const notDone = [];
  for (const args of pluginCmds) {
    let r = run("claude", args, { allowFail: true });
    // A plugin turned on but never installed has nothing to update.
    if (!r.ok && !r.missing && args[1] === "update") r = run("claude", ["plugin", "install", ...args.slice(2)], { allowFail: true });
    if (!r.ok) notDone.push(`claude ${args.join(" ")}`);
    if (r.missing) {
      notDone.push(...pluginCmds.slice(pluginCmds.indexOf(args) + 1).map((a) => `claude ${a.join(" ")}`));
      break;
    }
  }
  writeFileSync(settingsPath, pinned.text);

  const checks = [
    ["wf doctor", [wf, ["doctor"]]],
    ["doc:check", [wf, ["doc:check"]]],
    ["ai:check", [wf, ["ai:check"]]],
  ].map(([name, [cmd, args]]) => [name, run(cmd, args, { allowFail: true }).ok]);

  const onBranch = run("git", ["branch", "--show-current"], { capture: true }).out.trim() || "a detached HEAD";
  console.log(`\nKit ${from} -> ${to}, on ${onBranch}.`);
  const changelog = readFileSync(join("node_modules", KIT, "CHANGELOG.md"), "utf8");
  for (const v of changesBetween(changelog, from, to)) {
    console.log(`- ${v.heading}`);
    for (const line of v.upgrade) console.log(`    ${line}`);
  }
  for (const [name, ok] of checks) console.log(`${ok ? "OK  " : "FAIL"} ${name}`);
  if (notDone.length) console.log(`Claude Code's plugins were not all updated; run:\n  ${notDone.join("\n  ")}`);
  process.exitCode = checks.every(([, ok]) => ok) && !notDone.length ? 0 : 1;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    main();
  } catch (err) {
    console.error(err.message);
    process.exitCode = 1;
  }
}
