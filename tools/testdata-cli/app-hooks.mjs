// Freeorbit's hooks for the kit's app driver (`wf app`) and `wf try`
// (`app.hooks` in .workflow/config.json). Before a start, `prepare` builds a
// synthetic journey state with freeorbit-testdata, reads the scenario's test
// settings, and starts the test services it names. After a stop, `stop` stops
// them. The steps are in docs/app/app-testing.md; what `wf try` adds, the
// scenario list and its questions, is in try-hooks.mjs.

import { cpSync, existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

import { loadArchive, startMail, stopMail } from "./try-hooks.mjs";

export { asks, files, plan, scenarios } from "./try-hooks.mjs";

const LIST = "cargo run -p freeorbit-testdata -- list";

/** The scenario and cache folder a start names, after checking they fit together. */
export function scenarioArgs(args) {
  // The window always opens on the user's screen, so they can watch.
  if (args.includes("--virtual")) throw new Error("--virtual was removed: the app always opens on your screen");
  const at = args.indexOf("--scenario");
  const scenario = at >= 0 ? args[at + 1] : null;
  if (at >= 0 && (!scenario || scenario.startsWith("--"))) throw new Error(`usage: start --fresh --scenario <name>; list them with: ${LIST}`);
  if (scenario && (!args.includes("--fresh") || args.includes("--real"))) throw new Error("--scenario needs --fresh, and cannot use --real");
  const cacheAt = args.indexOf("--cache");
  return { scenario, cache: cacheAt >= 0 ? resolve(args[cacheAt + 1]) : null };
}

/** The test-data tool: the built binary when there is one, else cargo run. */
function tool(root, built) {
  const binary = join(root, "target/debug/freeorbit-testdata");
  return built && existsSync(binary) ? [binary, []] : ["cargo", ["run", "--quiet", "-p", "freeorbit-testdata", "--"]];
}

/** Settings from a scenario's test-env.json that the app reads at start: only FREEORBIT_ ones. */
export function testEnv(wanted) {
  return Object.fromEntries(Object.entries(wanted).filter(([key]) => /^FREEORBIT_[A-Z_]+$/.test(key)).map(([key, value]) => [key, String(value)]));
}

/**
 * Build a scenario into the data folder the app will read, and return what
 * the tool printed. With a cache folder, each scenario is built once into
 * <cache>/<name> and copied after, for a run of many starts. A second
 * instance builds at the first instance's path, one at a time, and copies it
 * to its own; not through the private mount, since a mail-server scenario
 * runs Podman, which cannot nest in it.
 */
export async function buildScenario({ root, dataHome, instance, appData, seenData, lockSeenData, sh }, scenario, cache) {
  const cached = cache ? join(cache, scenario) : null;
  let out;
  if (cached && existsSync(join(cached, "built.txt"))) {
    out = readFileSync(join(cached, "built.txt"), "utf8");
  } else {
    // A run with a cache calls the built tool, since cargo run locks the build folder and parallel apps would wait in turn.
    const [cmd, pre] = tool(root, Boolean(cached));
    const where = instance ? seenData : dataHome;
    const unlock = instance ? await lockSeenData() : () => {};
    try {
      if (instance) rmSync(appData(seenData), { recursive: true, force: true });
      const res = sh(cmd, [...pre, "scenario", scenario, "--data", appData(where)], { cwd: root });
      if (!res.ok) throw new Error(`scenario ${scenario} failed:\n${res.out.trim()}`);
      out = res.out;
      if (cached) {
        cpSync(appData(where), join(cached, "data"), { recursive: true });
        writeFileSync(join(cached, "built.txt"), out);
      } else if (instance) cpSync(appData(where), appData(dataHome), { recursive: true });
      if (instance) rmSync(appData(seenData), { recursive: true, force: true });
    } finally {
      unlock();
    }
  }
  if (cached && !existsSync(appData(dataHome))) cpSync(join(cached, "data"), appData(dataHome), { recursive: true });
  return out;
}

/**
 * Start the test services a scenario's test-env.json asks for. A cached copy
 * was built in an earlier start, so a service may have stopped since, and the
 * settings say what it needs rather than the build (MOD-113).
 */
export function startServices(root, wanted, sh, started = null) {
  const [cmd, pre] = tool(root, true);
  const start = (name, args, up) => {
    // A try records only what was not already running, such as for an agent's wf app, so it stops only its own.
    const was = started ? up() : true;
    const res = sh(cmd, [...pre, ...args], { cwd: root });
    if (!res.ok) throw new Error(`${args.join(" ")} failed:\n${res.out.trim()}`);
    if (!was) started.push(name);
  };
  if (wanted.FREEORBIT_TEST_STAND_IN) start("model", ["model", "start"], () => sh("systemctl", ["--user", "is-active", "--quiet", MODEL_UNIT]).ok);
  // A screen that reads mail live needs the screens' GreenMail up (chunk 35i).
  if (wanted.FREEORBIT_TEST_GREENMAIL) start("greenmail", ["greenmail", "screen-start"], () => sh("podman", ["container", "exists", SCREEN_GREENMAIL]).ok);
}

const MODEL_UNIT = "freeorbit-agent-model";
const SCREEN_GREENMAIL = "freeorbit-greenmail-screen";

/** Stop the screens' GreenMail through the test-data tool, which owns its container (MOD-376); a start brings it up again. */
export function stopScreenMail(root, sh) {
  const [cmd, pre] = tool(root, true);
  sh(cmd, [...pre, "greenmail", "screen-stop"], { cwd: root });
}

/** Stop the stand-in model, or the screens' GreenMail. */
function stopService(name, sh, root) {
  if (name === "model") {
    sh("systemctl", ["--user", "stop", MODEL_UNIT]);
    sh("systemctl", ["--user", "reset-failed", MODEL_UNIT]);
  } else if (name === "greenmail") stopScreenMail(root, sh);
}

/**
 * The display settings a start passes to the app when they are set, so it can
 * run on a hidden X display, and the capture's ask for motion (D-APP-130).
 */
export function displayEnv(from) {
  const keys = ["GDK_BACKEND", "WEBKIT_DISABLE_DMABUF_RENDERER", "LIBGL_ALWAYS_SOFTWARE", "FREEORBIT_AGENT_MOTION"];
  return Object.fromEntries(keys.filter((key) => from[key]).map((key) => [key, from[key]]));
}

export async function prepare(ctx) {
  const { root, args, dataHome, appData, sh } = ctx;
  const { scenario, cache } = scenarioArgs(args);
  const env = {};
  let today = null;
  if (scenario) {
    const out = await buildScenario(ctx, scenario, cache);
    console.log(out.trim());
    // A scenario built around a day opens the app on that day, so due dates read as the spec means.
    today = out.match(/^today: (\d{4}-\d{2}-\d{2})$/m)?.[1] ?? null;
  }
  if (today) env.FREEORBIT_TODAY = today;
  if (ctx.env.FREEORBIT_TEST_MODEL) env.FREEORBIT_TEST_MODEL = "1";
  // The capture script runs the app on a hidden X display (D-APP-116): pass its display settings on.
  Object.assign(env, displayEnv(ctx.env));
  // A scenario can name test settings for the app's start, such as the
  // stand-in's update feed, in its data folder (chunk 35g).
  // A try notes what it starts in ctx.state as it goes, so stop undoes it even if a later step fails.
  const trying = ctx.purpose === "try";
  const undo = trying ? ctx.state : null;
  if (undo) undo.started = [];
  const file = dataHome ? join(appData(dataHome), "test-env.json") : null;
  if (file && existsSync(file)) {
    const wanted = JSON.parse(readFileSync(file, "utf8"));
    Object.assign(env, testEnv(wanted));
    startServices(root, wanted, sh, undo?.started ?? null);
  }
  // wf try, for a person: the archive they chose, and the mail server with what to type.
  const messages = [];
  if (trying) {
    if (ctx.answers.archive) messages.push(loadArchive(ctx.scenario, ctx.answers, appData(dataHome)));
    if (ctx.scenario.mail) {
      undo.mail = true;
      messages.push(startMail(ctx.scenario));
    }
  }
  return { env, state: { scenario, today }, note: today ? `today ${today}` : null, message: messages.join("\n\n") || null };
}

export async function stop({ root, instance, sh, purpose, state }) {
  // A try stops only what it started; each step on its own, so one failing does not skip the rest.
  if (purpose === "try") {
    const steps = [...(state?.started ?? []).map((name) => () => stopService(name, sh, root)), ...(state?.mail ? [stopMail] : [])];
    for (const step of steps) {
      try {
        step();
      } catch (error) {
        console.error(`could not stop everything: ${error.message}`);
      }
    }
    return;
  }
  // Other instances may still use the stand-in model and GreenMail, so only the first one stops them.
  if (instance) return;
  stopService("model", sh, root);
  stopService("greenmail", sh, root);
}
