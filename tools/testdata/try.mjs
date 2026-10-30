#!/usr/bin/env node
// Open the app at a test scenario, by hand. Run it from the repo:
//
//   pnpm try                          ask which plugin, which scenario, and which test archive
//   pnpm try degoogle-gmail           that plugin's scenarios, then ask
//   pnpm try gmail-prepare-started    that scenario, then ask about an archive
//   pnpm try gmail-prepare-started --archive small --read    no questions
//   pnpm try gmail-move-ready --keep  reopen last time's copy, as you left it
//   pnpm try --files                  where the test archives and fixtures are
//   pnpm try --dry-run                ask the questions, then say what it would do
//
// --archive takes a profile (tiny, small, typical, large, huge, empty), a
// fixture name such as takeout-truncated, or a path. --read reads it too.
//
// Each scenario gets its own data folder under ~/.cache/dealphabet-try/, so
// your real data folder and your real keychain entries are never touched.
// The app runs as `pnpm dev`, with hot reload, until you close the window.
// A scenario that needs a mail server gets GreenMail, started before the app
// and stopped after it, with what to type where printed first.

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
const dryRun = args.includes("--dry-run");
const archiveArg = flag("--archive");
const name = args.find((a, i) => !a.startsWith("--") && args[i - 1] !== "--archive");
const interactive = process.stdin.isTTY && process.stdout.isTTY;

function testdata(...rest) {
  return spawnSync("cargo", ["run", "--quiet", "-p", "dealphabet-testdata", "--", ...rest], {
    cwd: REPO,
    encoding: "utf8",
  });
}

/** Every scenario with its plugin and, if it needs one, the mail-server hint. */
function scenarios() {
  const out = testdata("list", "--tsv");
  if (out.status !== 0) {
    console.error(out.stderr || out.stdout);
    process.exit(1);
  }
  return out.stdout
    .trim()
    .split("\n")
    .map((line) => {
      const [plugin, pluginName, id, about, hint] = line.split("\t");
      return { plugin, pluginName, id, about, mail: hint ? hint.replaceAll("\\n", "\n") : null };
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

/**
 * The command that opens this again with no questions, and the steps it
 * runs, so the same run can be repeated or done by hand.
 */
function printCommands(chosen, archive, archiveId, read) {
  const home = join(HOME, chosen.id);
  const shown = (path) => path.replace(homedir(), "~");
  const again = ["pnpm try", chosen.id, ...(archiveId ? ["--archive", archiveId] : []), ...(read ? ["--read"] : [])];
  console.log("\nTo open this again with no questions:");
  console.log(`  ${again.join(" ")}`);
  console.log(`  pnpm try ${chosen.id} --keep          # reopen it as you left it`);
  console.log("\nWhat that runs, if you want to do it by hand:");
  const steps = [];
  if (chosen.mail) steps.push("cargo run -p dealphabet-testdata -- greenmail start");
  steps.push(`cargo run -p dealphabet-testdata -- scenario ${chosen.id} --data ${shown(join(home, APP_DIR))}`);
  if (archive) {
    steps.push(
      `cargo run -p dealphabet-testdata -- archive degoogle-gmail ${shown(archive.path)} --data ${shown(join(home, APP_DIR))}${read ? " --read" : ""}`,
    );
  }
  steps.push(`XDG_DATA_HOME=${shown(home)} pnpm dev`);
  if (chosen.mail) steps.push("cargo run -p dealphabet-testdata -- greenmail stop   # after you close the app");
  for (const step of steps) console.log(`  ${step}`);
}

/** Ask for one of `items` by number or by `key`. */
async function choose(rl, title, items, key, line) {
  console.log(`\n${title}\n`);
  items.forEach((item, i) => console.log(`  ${String(i + 1).padStart(2)}. ${line(item)}`));
  const pick = await ask(rl, "\nNumber or name: ");
  const found = items[Number(pick) - 1] ?? items.find((item) => item[key] === pick);
  if (!found) {
    console.error(`No ${pick}.`);
    process.exit(1);
  }
  return found;
}

/** Start GreenMail, which fills the Gmail side too, and return its IMAP port. */
function startMailServer() {
  console.log("\nStarting the GreenMail mail server (Podman) ...");
  const out = testdata("greenmail", "start");
  if (out.status !== 0) {
    console.error(out.stderr || out.stdout);
    process.exit(1);
  }
  const port = /port:\s+(\d+) \(IMAP\)/.exec(out.stdout)?.[1];
  if (!port) {
    console.error(out.stdout);
    process.exit(1);
  }
  return port;
}

async function main() {
  if (args.includes("--files")) {
    printFiles();
    return;
  }
  const all = scenarios();
  const plugins = [...new Map(all.map((s) => [s.plugin, { plugin: s.plugin, pluginName: s.pluginName }])).values()];
  let chosen = all.find((s) => s.id === name) ?? null;
  let plugin = chosen ? chosen.plugin : plugins.find((p) => p.plugin === name)?.plugin ?? null;
  if (name && !chosen && !plugin) {
    console.error(`No plugin or scenario called ${name}. Run pnpm try to see them.`);
    process.exit(1);
  }
  let archive = archiveArg ? resolveArchive(archiveArg) : null;
  let archiveId = archiveArg ?? null;
  let read = wantRead;
  let rl = null;

  if (!chosen) {
    if (!interactive) {
      for (const p of plugins.filter((p) => !plugin || p.plugin === plugin)) {
        console.log(`\n${p.pluginName} (pnpm try ${p.plugin})`);
        for (const s of all.filter((s) => s.plugin === p.plugin)) console.log(`  ${s.id.padEnd(28)} ${s.about}`);
      }
      console.log("\nOpen one with: pnpm try <scenario>");
      return;
    }
    rl = createInterface({ input: process.stdin, output: process.stdout });
    if (!plugin) {
      plugin = (await choose(rl, "Which plugin?", plugins, "plugin", (p) => `${p.pluginName.padEnd(22)} ${p.plugin}`)).plugin;
    }
    const mine = all.filter((s) => s.plugin === plugin);
    chosen = await choose(rl, "Which scenario?", mine, "id", (s) => `${s.id.padEnd(28)} ${s.mail ? "[mail server] " : ""}${s.about}`);
  }

  if (!archive && interactive && !keep && chosen.plugin === "degoogle-gmail" && !chosen.mail) {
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
      archiveId = id;
      const def = archive.isFixture ? "n" : "y";
      const answer = (await ask(rl, `Read it now? (${def === "y" ? "Y/n" : "y/N"}) `)).toLowerCase() || def;
      read = answer.startsWith("y");
      if (archive.isFixture && !read) console.log("Press Read this archive on Prepare to see what the app does with it.");
    }
  }
  rl?.close();

  printCommands(chosen, archive, archiveId, read);

  if (dryRun) {
    console.log(`\nWould open ${chosen.id} (${chosen.pluginName})${archive ? ` with ${archive.path}${read ? ", read" : ""}` : ""}.`);
    if (chosen.mail) console.log(`It would start GreenMail and print:\n${chosen.mail.replace(/^/gm, "  ")}`);
    return;
  }

  const home = join(HOME, chosen.id);
  const data = join(home, APP_DIR);
  if (!keep || !existsSync(data)) {
    rmSync(home, { recursive: true, force: true });
    mkdirSync(home, { recursive: true });
    console.log(`\nBuilding ${chosen.id} in ${home} ...`);
    const out = testdata("scenario", chosen.id, "--data", data);
    if (out.status !== 0) {
      console.error(out.stderr || out.stdout);
      process.exit(1);
    }
  } else {
    console.log(`\nOpening last time's ${chosen.id} in ${home} ...`);
  }
  if (archive) {
    const out = testdata("archive", "degoogle-gmail", archive.path, "--data", data, ...(read ? ["--read"] : []));
    console.log((out.stdout || out.stderr).trim());
    if (out.status !== 0) process.exit(1);
  }

  let stopMail = () => {};
  if (chosen.mail) {
    const port = startMailServer();
    stopMail = () => {
      console.log("\nStopping the GreenMail mail server ...");
      testdata("greenmail", "stop");
    };
    console.log("\nThis scenario uses the GreenMail mail server. In the app, type:\n");
    console.log(chosen.mail.replaceAll("{port}", port).replace(/^/gm, "  "));
    console.log("\nKeep this terminal open. GreenMail stops when you close the app.");
  }

  console.log("\nStarting the app. Your real data folder is not used. Close the window to stop.\n");
  const app = spawn("pnpm", ["dev"], { cwd: REPO, stdio: "inherit", env: { ...process.env, XDG_DATA_HOME: home } });
  const finish = (code) => {
    stopMail();
    process.exit(code ?? 0);
  };
  app.on("exit", finish);
  process.on("SIGINT", () => app.kill("SIGINT"));
}

await main();
