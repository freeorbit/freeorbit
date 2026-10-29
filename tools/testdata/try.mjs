#!/usr/bin/env node
// Open the app at a test scenario, by hand. Run it from the repo:
//
//   pnpm try                          ask which scenario, and which test archive to load
//   pnpm try gmail-prepare-started    that scenario, then ask about an archive
//   pnpm try gmail-prepare-started --archive small --read    no questions
//   pnpm try gmail-move-ready --keep  reopen last time's copy, as you left it
//   pnpm try --files                  where the test archives and fixtures are
//
// --archive takes a profile (tiny, small, typical, large, huge, empty), a
// fixture name such as takeout-truncated, or a path. --read reads it too.
//
// Each scenario gets its own data folder under ~/.cache/dealphabet-try/, so
// your real data folder and your real keychain entries are never touched.
// The app runs as `pnpm dev`, with hot reload, until you close the window.

import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline/promises";
import { fileURLToPath } from "node:url";

const REPO = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const HOME = join(homedir(), ".cache", "dealphabet-try");
// Where the app keeps its data inside XDG_DATA_HOME (its Tauri identifier).
const APP_DIR = "app.dealphabet.desktop";
const PROFILES = join(REPO, "target/testdata/degoogle-gmail");
const FIXTURES = join(REPO, "tools/testdata/fixtures/degoogle-gmail");
const PROFILE_NAMES = [
  ["tiny", "25 messages, 6 contacts"],
  ["small", "600 messages, 60 contacts"],
  ["typical", "9,000 messages, 400 contacts"],
  ["large", "60,000 messages, slow to make"],
  ["huge", "250,000 messages, slow to make"],
  ["empty", "an empty mailbox"],
];

const args = process.argv.slice(2);
const flag = (name) => {
  const at = args.indexOf(name);
  return at >= 0 ? args[at + 1] : undefined;
};
const keep = args.includes("--keep");
const wantRead = args.includes("--read");
const archiveArg = flag("--archive");
const name = args.find((a, i) => !a.startsWith("--") && args[i - 1] !== "--archive");
const interactive = process.stdin.isTTY && process.stdout.isTTY;

function testdata(...rest) {
  return spawnSync("cargo", ["run", "--quiet", "-p", "dealphabet-testdata", "--", ...rest], {
    cwd: REPO,
    encoding: "utf8",
  });
}

function scenarios() {
  const out = testdata("list");
  if (out.status !== 0) {
    console.error(out.stderr || out.stdout);
    process.exit(1);
  }
  return out.stdout
    .trim()
    .split("\n")
    .map((line) => {
      const [id, ...about] = line.trim().split(/\s{2,}/);
      return { id, about: about.join(" ") };
    });
}

/** Archive fixtures: a zip, or a folder of numbered parts, with what is wrong with each. */
function fixtures() {
  const readme = existsSync(join(FIXTURES, "README.md")) ? readFileSync(join(FIXTURES, "README.md"), "utf8") : "";
  const about = (file) => readme.match(new RegExp("\\| `" + file.replace(/[.]/g, "\\.") + "/?` \\| ([^|]+)\\|"))?.[1]?.trim() ?? "";
  return readdirSync(FIXTURES)
    .filter((f) => f.endsWith(".zip") || (statSync(join(FIXTURES, f)).isDirectory() && f.startsWith("takeout")))
    .map((f) => {
      const dir = statSync(join(FIXTURES, f)).isDirectory();
      const path = dir ? join(FIXTURES, f, readdirSync(join(FIXTURES, f)).sort()[0]) : join(FIXTURES, f);
      return { id: f.replace(/\.zip$/, ""), path, about: about(f) };
    });
}

/** The archive for a profile, made first if it is missing. */
function profile(id) {
  const path = join(PROFILES, `${id}.zip`);
  if (!existsSync(path)) {
    console.log(`Making the ${id} test archive ...`);
    mkdirSync(PROFILES, { recursive: true });
    const out = testdata("generate", "degoogle-gmail", id, "--format", "zip", "--out", path);
    if (out.status !== 0) {
      console.error(out.stderr || out.stdout);
      process.exit(1);
    }
  }
  return path;
}

function resolveArchive(arg) {
  if (PROFILE_NAMES.some(([id]) => id === arg)) return { path: profile(arg), isFixture: false };
  const fixture = fixtures().find((f) => f.id === arg);
  if (fixture) return { path: fixture.path, isFixture: true };
  if (existsSync(arg)) return { path: resolve(arg), isFixture: false };
  console.error(`No profile, fixture, or file called ${arg}. See: pnpm try --files`);
  process.exit(1);
}

function printFiles() {
  console.log("Test archives (profiles). pnpm try makes a missing one for you:");
  for (const [id, about] of PROFILE_NAMES) {
    const path = join(PROFILES, `${id}.zip`);
    console.log(`  ${id.padEnd(8)} ${about.padEnd(32)} ${existsSync(path) ? path : "(not made yet)"}`);
  }
  console.log("\nEdge-case archives (fixtures):");
  for (const f of fixtures()) console.log(`  ${f.id.padEnd(28)} ${f.about}\n  ${"".padEnd(28)} ${f.path}`);
  console.log(`\nOther fixtures, and what each one is: ${join(FIXTURES, "README.md")}`);
}

async function ask(rl, question) {
  return (await rl.question(question)).trim();
}

async function main() {
  if (args.includes("--files")) {
    printFiles();
    return;
  }
  const all = scenarios();
  let chosen = name;
  let archive = archiveArg ? resolveArchive(archiveArg) : null;
  let read = wantRead;
  let rl = null;

  if (!chosen) {
    if (!interactive) {
      console.log("Scenarios. Open one with: pnpm try <name>\n");
      for (const s of all) console.log(`${s.id.padEnd(28)} ${s.about}`);
      return;
    }
    rl = createInterface({ input: process.stdin, output: process.stdout });
    console.log("Which scenario?\n");
    all.forEach((s, i) => console.log(`  ${String(i + 1).padStart(2)}. ${s.id.padEnd(28)} ${s.about}`));
    const pick = await ask(rl, "\nNumber or name: ");
    chosen = all[Number(pick) - 1]?.id ?? all.find((s) => s.id === pick)?.id;
    if (!chosen) {
      console.error(`No scenario ${pick}.`);
      process.exit(1);
    }
  }
  if (!all.some((s) => s.id === chosen)) {
    console.error(`No scenario ${chosen}. Run pnpm try to see them.`);
    process.exit(1);
  }

  if (!archive && interactive && !keep && chosen.startsWith("gmail-")) {
    rl ??= createInterface({ input: process.stdin, output: process.stdout });
    const fx = fixtures();
    console.log("\nLoad a test archive into it, as if you chose it on Prepare?\n");
    PROFILE_NAMES.forEach(([id, about], i) => console.log(`  ${String(i + 1).padStart(2)}. ${id.padEnd(28)} ${about}`));
    fx.forEach((f, i) => console.log(`  ${String(PROFILE_NAMES.length + i + 1).padStart(2)}. ${f.id.padEnd(28)} ${f.about}`));
    const pick = await ask(rl, "\nNumber or name, or Enter to keep the scenario's own: ");
    if (pick) {
      const n = Number(pick);
      const id = n ? (n <= PROFILE_NAMES.length ? PROFILE_NAMES[n - 1]?.[0] : fx[n - PROFILE_NAMES.length - 1]?.id) : pick;
      if (!id) {
        console.error(`No archive ${pick}.`);
        process.exit(1);
      }
      archive = resolveArchive(id);
      const def = archive.isFixture ? "n" : "y";
      const answer = (await ask(rl, `Read it now? (${def === "y" ? "Y/n" : "y/N"}) `)).toLowerCase() || def;
      read = answer.startsWith("y");
      if (archive.isFixture && !read) console.log("Press Read this archive on Prepare to see what the app does with it.");
    }
  }
  rl?.close();

  const home = join(HOME, chosen);
  const data = join(home, APP_DIR);
  if (!keep || !existsSync(data)) {
    rmSync(home, { recursive: true, force: true });
    mkdirSync(home, { recursive: true });
    console.log(`\nBuilding ${chosen} in ${home} ...`);
    const out = testdata("scenario", chosen, "--data", data);
    if (out.status !== 0) {
      console.error(out.stderr || out.stdout);
      process.exit(1);
    }
  } else {
    console.log(`\nOpening last time's ${chosen} in ${home} ...`);
  }
  if (archive) {
    const out = testdata("archive", "degoogle-gmail", archive.path, "--data", data, ...(read ? ["--read"] : []));
    console.log((out.stdout || out.stderr).trim());
    if (out.status !== 0) process.exit(1);
  }
  console.log("Starting the app. Your real data folder is not used. Close the window to stop.\n");
  const app = spawn("pnpm", ["dev"], { cwd: REPO, stdio: "inherit", env: { ...process.env, XDG_DATA_HOME: home } });
  app.on("exit", (code) => process.exit(code ?? 0));
}

await main();
