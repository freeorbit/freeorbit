import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { buildScenario, displayEnv, scenarioArgs, startServices, stop, testEnv } from "./app-hooks.mjs";

/** A stand-in project and app: sh records each call and, for a scenario, writes its data where asked. */
function fake({ instance = 0, fail = false } = {}) {
  const top = mkdtempSync(join(tmpdir(), "app-hooks-"));
  const calls = [];
  const locks = [];
  const ctx = {
    root: join(top, "repo"),
    dataHome: join(top, instance ? "agent-2/data" : "agent/data"),
    instance,
    seenData: join(top, "agent/data"),
    appData: (home) => join(home, "org.test.app"),
    lockSeenData: async () => {
      locks.push("held");
      return () => locks.push("released");
    },
    sh: (cmd, args) => {
      calls.push([cmd, ...args].join(" "));
      if (fail) return { ok: false, out: "no such scenario" };
      const at = args.indexOf("--data");
      if (at >= 0) {
        mkdirSync(args[at + 1], { recursive: true });
        writeFileSync(join(args[at + 1], "app.sqlite"), "built");
      }
      return { ok: true, out: "built\ntoday: 2026-03-01\n" };
    },
  };
  return { top, ctx, calls, locks };
}

test("a scenario needs --fresh, never --real, and a name", () => {
  assert.deepEqual(scenarioArgs(["--fresh", "--scenario", "gmail-fresh"]), { scenario: "gmail-fresh", cache: null });
  assert.deepEqual(scenarioArgs(["--fresh"]), { scenario: null, cache: null });
  assert.throws(() => scenarioArgs(["--scenario", "gmail-fresh"]), /needs --fresh/);
  assert.throws(() => scenarioArgs(["--fresh", "--real", "--scenario", "gmail-fresh"]), /cannot use --real/);
  assert.throws(() => scenarioArgs(["--fresh", "--scenario"]), /usage: start --fresh --scenario/);
  assert.throws(() => scenarioArgs(["--fresh", "--scenario", "--size"]), /usage: start --fresh --scenario/);
  assert.throws(() => scenarioArgs(["--virtual"]), /--virtual was removed/);
  assert.equal(scenarioArgs(["--fresh", "--scenario", "a", "--cache", "/c"]).cache, "/c");
});

test("only FREEORBIT_ settings from test-env.json reach the app, as strings", () => {
  assert.deepEqual(testEnv({ FREEORBIT_TEST_STAND_IN: true, FREEORBIT_UPDATE_FEED: "http://127.0.0.1:11435/feed", PATH: "/evil", freeorbit_x: "1" }), {
    FREEORBIT_TEST_STAND_IN: "true",
    FREEORBIT_UPDATE_FEED: "http://127.0.0.1:11435/feed",
  });
});

test("a scenario is built into the app's data folder, and a failed build says why", async () => {
  const { ctx, calls } = fake();
  assert.match(await buildScenario(ctx, "gmail-fresh", null), /today: 2026-03-01/);
  assert.equal(readFileSync(join(ctx.appData(ctx.dataHome), "app.sqlite"), "utf8"), "built");
  assert.match(calls[0], /^cargo run --quiet -p freeorbit-testdata -- scenario gmail-fresh --data /);
  await assert.rejects(buildScenario(fake({ fail: true }).ctx, "nope", null), /scenario nope failed:\nno such scenario/);
});

test("with a cache, a scenario is built once and copied for each later start", async () => {
  const { top, ctx, calls } = fake();
  const cache = join(top, "cache");
  await buildScenario(ctx, "gmail-fresh", cache);
  assert.ok(existsSync(join(cache, "gmail-fresh/built.txt")));
  assert.ok(existsSync(join(cache, "gmail-fresh/data/app.sqlite")));
  const again = fake();
  again.ctx.root = ctx.root;
  assert.match(await buildScenario({ ...again.ctx }, "gmail-fresh", cache), /today: 2026-03-01/);
  assert.deepEqual(again.calls, [], "the second start builds nothing");
  assert.equal(readFileSync(join(again.ctx.appData(again.ctx.dataHome), "app.sqlite"), "utf8"), "built");
  assert.equal(calls.length, 1);
});

test("a second instance builds at the first one's path under the lock, then keeps its own copy", async () => {
  const { ctx, calls, locks } = fake({ instance: 2 });
  await buildScenario(ctx, "gmail-fresh", null);
  assert.ok(calls[0].includes(`--data ${ctx.appData(ctx.seenData)}`), "built where the app sees its data");
  assert.deepEqual(locks, ["held", "released"]);
  assert.equal(readFileSync(join(ctx.appData(ctx.dataHome), "app.sqlite"), "utf8"), "built", "copied to its own folder");
  assert.equal(existsSync(ctx.appData(ctx.seenData)), false, "the shared path is left empty for the next instance");
});

test("only the services the settings name start, and a failed start says so", () => {
  const calls = [];
  const ok = (cmd, args) => (calls.push(args.slice(-2).join(" ")), { ok: true, out: "" });
  startServices("/nowhere", { FREEORBIT_TEST_STAND_IN: true }, ok);
  startServices("/nowhere", { FREEORBIT_TEST_GREENMAIL: true, FREEORBIT_UPDATE_FEED: "x" }, ok);
  startServices("/nowhere", {}, ok);
  assert.deepEqual(calls, ["model start", "greenmail screen-start"]);
  assert.throws(() => startServices("/nowhere", { FREEORBIT_TEST_STAND_IN: true }, () => ({ ok: false, out: "port taken" })), /model start failed:\nport taken/);
});

test("a try notes only the services that were not already running, and stops only those", async () => {
  const calls = [];
  // The stand-in model is already up, such as for an agent's wf app; the screens' GreenMail is not.
  const sh = (cmd, args) => {
    calls.push([cmd, ...args].join(" "));
    if (cmd === "systemctl" && args.includes("is-active")) return { ok: true, out: "" };
    if (cmd === "podman" && args.includes("exists")) return { ok: false, out: "" };
    return { ok: true, out: "" };
  };
  const started = [];
  startServices("/nowhere", { FREEORBIT_TEST_STAND_IN: true, FREEORBIT_TEST_GREENMAIL: true }, sh, started);
  assert.deepEqual(started, ["greenmail"]);
  calls.length = 0;
  await stop({ root: "/nowhere", instance: 0, sh, purpose: "try", state: { started } });
  // The test-data tool stops the GreenMail it started (MOD-376).
  assert.deepEqual(calls, ["cargo run --quiet -p freeorbit-testdata -- greenmail screen-stop"]);
});

test("a start passes on only the hidden display's settings that are set (D-APP-116)", () => {
  assert.deepEqual(displayEnv({ GDK_BACKEND: "x11", LIBGL_ALWAYS_SOFTWARE: "1", FREEORBIT_AGENT_MOTION: "1", HOME: "/home/x", WAYLAND_DISPLAY: "wayland-0" }), {
    GDK_BACKEND: "x11",
    LIBGL_ALWAYS_SOFTWARE: "1",
    FREEORBIT_AGENT_MOTION: "1",
  });
  assert.deepEqual(displayEnv({}), {});
});
