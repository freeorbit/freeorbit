// Freeorbit's hooks for the kit's app driver (`wf app`, `app.hooks` in
// .workflow/config.json). Before a start, `prepare` builds a synthetic
// journey state with freeorbit-testdata, reads the scenario's test settings,
// and starts the test services it names. After a stop, `stop` stops them.
// The steps are in docs/app/app-testing.md.

import { cpSync, existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { execFileSync } from "node:child_process";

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

export async function prepare(ctx) {
  const { root, args, dataHome, instance, appData, seenData, lockSeenData, sh } = ctx;
  const { scenario, cache } = scenarioArgs(args);
  const env = {};
  const state = { scenario };
  let today = null;
  if (scenario) {
    // --cache <dir> builds each scenario once into <dir>/<name> and copies it after, for a run of many starts.
    const cached = cache ? join(cache, scenario) : null;
    let out;
    if (cached && existsSync(join(cached, "built.txt"))) {
      out = readFileSync(join(cached, "built.txt"), "utf8");
    } else {
      // Built where the app reads it, since a scenario can keep its own paths, then kept.
      // A run with a cache calls the built tool, since cargo run locks the build folder and parallel apps would wait in turn.
      const [cmd, pre] = tool(root, Boolean(cached));
      // A second instance builds at the shared path, one at a time, and keeps a copy.
      // Not through the private mount: a mail-server scenario runs Podman, which cannot nest in it.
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
    console.log(out.trim());
    // A scenario built around a day opens the app on that day, so due dates read as the spec means.
    today = out.match(/^today: (\d{4}-\d{2}-\d{2})$/m)?.[1] ?? null;
  }
  if (today) env.FREEORBIT_TODAY = today;
  state.today = today;
  if (ctx.env.FREEORBIT_TEST_MODEL) env.FREEORBIT_TEST_MODEL = "1";
  // A scenario can name test settings for the app's start, such as the
  // stand-in's update feed, in its data folder (chunk 35g).
  const file = dataHome ? join(appData(dataHome), "test-env.json") : null;
  if (file && existsSync(file)) {
    const wanted = JSON.parse(readFileSync(file, "utf8"));
    Object.assign(env, testEnv(wanted));
    // A cached copy was built in an earlier start, so the stand-in may have stopped since.
    const [cmd, pre] = tool(root, true);
    // The scenario says it needs the stand-in, so a cached copy starts it too (MOD-113).
    if (wanted.FREEORBIT_TEST_STAND_IN) execFileSync(cmd, [...pre, "model", "start"], { cwd: root, stdio: "ignore" });
    // A screen that reads mail live needs the screens' GreenMail up (chunk 35i).
    if (wanted.FREEORBIT_TEST_GREENMAIL) execFileSync(cmd, [...pre, "greenmail", "screen-start"], { cwd: root, stdio: "ignore" });
  }
  return { env, state, note: today ? `today ${today}` : null };
}

export async function stop({ instance, sh }) {
  // Other instances may still use the stand-in model and GreenMail, so only the first one stops them.
  if (instance) return;
  sh("systemctl", ["--user", "stop", "freeorbit-agent-model"]);
  sh("systemctl", ["--user", "reset-failed", "freeorbit-agent-model"]);
  sh("podman", ["rm", "-f", "-t", "0", "freeorbit-greenmail-screen"]);
}
