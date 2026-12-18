// Freeorbit's part of `wf try` (the kit opens the app for a person at a
// scenario; docs/workflow/testing-by-hand.md). app-hooks.mjs exports these:
//
//   scenarios  every freeorbit-testdata scenario, a set per plugin, grouped like the storyboard
//   asks       for a plugin with test archives: which one to load, and whether to read it
//   plan       the freeorbit-testdata steps, to run by hand
//   files      the test archives and fixtures, and where they are
//
// and prepare calls loadArchive and startMail for a try.

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { allScreens, parseReach } from "freeorbit-workflow/features/docs/lib/screens.mjs";

import { placeOf } from "../design/screen-scope.mjs";
import { groupScenarios } from "./picker.mjs";

const REPO = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
// The plugin id `list --tsv` gives a scenario of the app on its own.
const NO_PLUGIN = "app";
const profilesDir = (plugin) => join(REPO, "target/testdata", plugin);
const fixturesDir = (plugin) => join(REPO, "plugins", plugin, "testdata", "fixtures");
const shown = (path) => path.replace(homedir(), "~");

function testdata(...rest) {
  const out = spawnSync("cargo", ["run", "--quiet", "-p", "freeorbit-testdata", "--", ...rest], { cwd: REPO, encoding: "utf8" });
  if (out.status !== 0) throw new Error(`freeorbit-testdata ${rest.join(" ")} failed:\n${(out.stderr || out.stdout).trim()}`);
  return out.stdout;
}

/** A plugin's size profiles as [name, what it holds], asked once a run. The app on its own has none. */
const profiles = new Map();
function profileNames(plugin) {
  if (plugin === NO_PLUGIN) return [];
  if (!profiles.has(plugin)) {
    const rows = testdata("profiles", plugin, "--tsv").trim().split("\n").filter(Boolean).map((line) => line.split("\t"));
    profiles.set(plugin, rows);
  }
  return profiles.get(plugin);
}

/** Archive fixtures: a zip, or a folder of numbered parts, with what is wrong with each. */
function fixtures(plugin) {
  const FIXTURES = fixturesDir(plugin);
  if (!existsSync(FIXTURES)) return [];
  const readme = existsSync(join(FIXTURES, "README.md")) ? readFileSync(join(FIXTURES, "README.md"), "utf8") : "";
  const about = (file) => readme.match(new RegExp("\\| `" + file.replace(/[.]/g, "\\.") + "/?` \\| ([^|]+)\\|"))?.[1]?.trim() ?? "";
  const parts = (f) => readdirSync(join(FIXTURES, f)).filter((part) => part.endsWith(".zip"));
  return readdirSync(FIXTURES)
    .filter((f) => f.endsWith(".zip") || (statSync(join(FIXTURES, f)).isDirectory() && parts(f).length > 0))
    .map((f) => {
      const dir = statSync(join(FIXTURES, f)).isDirectory();
      const path = dir ? join(FIXTURES, f, parts(f).sort()[0]) : join(FIXTURES, f);
      return { id: f.replace(/\.zip$/, ""), path, about: about(f) };
    });
}

/** Where the archive a name stands for is, without making it: a profile, a fixture, or a path. */
function archivePath(plugin, arg) {
  if (profileNames(plugin).some(([id]) => id === arg)) return { path: join(profilesDir(plugin), `${arg}.zip`), isFixture: false, profile: true };
  const fixture = fixtures(plugin).find((f) => f.id === arg);
  if (fixture) return { path: fixture.path, isFixture: true };
  if (existsSync(arg)) return { path: resolve(arg), isFixture: false };
  throw new Error(`no profile, fixture, or file called ${arg}; see: pnpm try --files`);
}

/** The archive a name stands for, a missing profile made first. */
function resolveArchive(plugin, arg) {
  const archive = archivePath(plugin, arg);
  if (archive.profile) {
    const path = archive.path;
    if (!existsSync(path)) {
      console.log(`Making the ${arg} test archive ...`);
      mkdirSync(profilesDir(plugin), { recursive: true });
      testdata("generate", plugin, arg, "--format", "zip", "--out", path);
    }
  }
  return archive;
}

/** Every scenario, a set per plugin, each grouped under its storyboard section or screen part. */
export function scenarios(ctx) {
  const all = testdata("list", "--tsv")
    .trim()
    .split("\n")
    .map((line) => {
      const [plugin, pluginName, id, about, hint] = line.split("\t");
      return { id, about, set: plugin, setName: pluginName, mail: hint ? hint.replaceAll("\\n", "\n") : null, note: hint ? "mail server" : undefined };
    });
  const screens = allScreens(REPO, ctx.config);
  // A plugin's own screen list names its groups first; another list only fills in.
  const own = (id) => (screen) => screen.file.includes(id === NO_PLUGIN ? "/docs/app/" : `/docs/plugins/${id}/`);
  const sets = [...new Set(all.map((one) => one.set))];
  return sets.flatMap((set) =>
    groupScenarios(
      all.filter((one) => one.set === set),
      [...screens.filter(own(set)), ...screens.filter((screen) => !own(set)(screen))],
      placeOf,
      parseReach,
    ).flatMap((group) => group.items.map((one) => ({ ...one, group: group.name }))),
  );
}

/** For a plugin with test archives, which to load as if chosen in the plugin, then whether to read it. */
export function asks(scenario, answers, ctx) {
  if (ctx.keep || scenario.mail || scenario.set === NO_PLUGIN) return null;
  if (!("archive" in answers)) {
    const choices = [...profileNames(scenario.set).map(([id, about]) => ({ id, about })), ...fixtures(scenario.set)];
    if (!choices.length) return null;
    return { flag: "archive", question: "Load a test archive into it, as if you chose it in the plugin?", choices, other: "a path to an archive", skip: "keep the scenario's own" };
  }
  if (answers.archive && !("read" in answers)) {
    const fixture = fixtures(scenario.set).some((f) => f.id === answers.archive);
    return { flag: "read", question: fixture ? "Read it now? A fixture is often left for you to press Read in the plugin." : "Read it now?", yesNo: true, default: !fixture };
  }
  return null;
}

/** The test-data steps, to run by hand before the app opens. */
export function plan(scenario, answers, ctx) {
  if (answers.archive && scenario.set === NO_PLUGIN) throw new Error(`${scenario.id} has no plugin to load an archive into`);
  const data = shown(ctx.appData(ctx.dataHome));
  const steps = [];
  if (scenario.mail) steps.push("cargo run -p freeorbit-testdata -- greenmail start          # and greenmail stop after you close the app");
  steps.push(`cargo run -p freeorbit-testdata -- scenario ${scenario.id} --data ${data}`);
  if (answers.archive) steps.push(`cargo run -p freeorbit-testdata -- archive ${scenario.set} ${shown(archivePath(scenario.set, answers.archive).path)} --data ${data}${answers.read ? " --read" : ""}`);
  return steps;
}

/** The test archives and fixtures of each plugin, with where they are. */
export function files(ctx) {
  const lines = [];
  const plugins = [...new Map(scenarios(ctx).map((one) => [one.set, one.setName])).entries()].filter(([id]) => id !== NO_PLUGIN);
  for (const [plugin, name] of plugins) {
    lines.push(`${name}\n\nTest archives (profiles). pnpm try makes a missing one for you:`);
    for (const [id, about] of profileNames(plugin)) {
      const path = join(profilesDir(plugin), `${id}.zip`);
      lines.push(`  ${id.padEnd(8)} ${about.padEnd(32)} ${existsSync(path) ? path : "(not made yet)"}`);
    }
    lines.push("\nEdge-case archives (fixtures):");
    for (const f of fixtures(plugin)) lines.push(`  ${f.id.padEnd(28)} ${f.about}\n  ${"".padEnd(28)} ${f.path}`);
    lines.push(`\nOther fixtures, and what each one is: ${join(fixturesDir(plugin), "README.md")}\n`);
  }
  return lines.join("\n");
}

/** Load the chosen archive into a built scenario, and say what the tool did. */
export function loadArchive(scenario, answers, data) {
  const archive = resolveArchive(scenario.set, answers.archive);
  const out = testdata("archive", scenario.set, archive.path, "--data", data, ...(answers.read ? ["--read"] : []));
  if (archive.isFixture && !answers.read) return `${out.trim()}\nPress the read button in the plugin to see what the app does with it.`;
  return out.trim();
}

/** Start GreenMail, which each plugin fills with its own mail, and say what to type where. */
export function startMail(scenario) {
  console.log("\nStarting the GreenMail mail server (Podman) ...");
  const out = testdata("greenmail", "start");
  const port = /port:\s+(\d+) \(IMAP\)/.exec(out)?.[1];
  if (!port) throw new Error(`GreenMail gave no IMAP port:\n${out}`);
  const hint = scenario.mail.replaceAll("{port}", port).replace(/^/gm, "  ");
  return `This scenario uses the GreenMail mail server. In the app, type:\n\n${hint}\n\nKeep this terminal open. GreenMail stops when you close the app.`;
}

export const stopMail = () => {
  console.log("\nStopping the GreenMail mail server ...");
  testdata("greenmail", "stop");
};
