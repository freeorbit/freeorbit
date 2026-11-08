#!/usr/bin/env node
// Drives the Freeorbit desktop app for an agent: start it safely, read and
// act on the page through WebKit's remote inspector, then stop it.
// Run from anywhere; it finds the repo from its own path. See ../SKILL.md.

import { execFileSync, spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, statSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { clickTarget, groupName } from "./clickTarget.mjs";

const REPO = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
// FREEORBIT_AGENT_INSTANCE=N runs a second app beside the first, for a screen
// review in parallel: its own state, data, unit, and inspector port. Vite is shared.
const INSTANCE = Number(process.env.FREEORBIT_AGENT_INSTANCE ?? 0);
if (!Number.isInteger(INSTANCE) || INSTANCE < 0 || INSTANCE > 32) throw new Error("FREEORBIT_AGENT_INSTANCE is a number from 0 to 32");
const STATE = INSTANCE ? `/tmp/freeorbit-agent-${INSTANCE}` : "/tmp/freeorbit-agent";
const DATA = join(STATE, "data");
// A second instance keeps its data in its own folder, but the app and the
// test-data tool see it at the first instance's path, through a private
// mount, so a screen shows the same path whichever app shot it.
const SEEN_DATA = "/tmp/freeorbit-agent/data";
const MOUNT = INSTANCE ? ["-p", "PrivateUsers=yes", "-p", `BindPaths=${DATA}:${SEEN_DATA}`] : [];
const APP_DATA = (base) => join(base, "org.freeorbit.desktop");
const BINARY = join(REPO, "target/debug/freeorbit-desktop");
const INSPECTOR = `127.0.0.1:${9333 + INSTANCE}`;
const VITE_URL = "http://localhost:1420/";
// The stand-in model is started by the scenarios that point the assistant at it (chunk 35f).
const UNITS = { vite: "freeorbit-agent-vite", app: INSTANCE ? `freeorbit-agent-app-${INSTANCE}` : "freeorbit-agent-app", model: "freeorbit-agent-model" };
const MEMORY_MAX = "1500M";
const RUNTIME_MAX_SEC = "900";

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function sh(cmd, args, opts = {}) {
  const res = spawnSync(cmd, args, { encoding: "utf8", ...opts });
  return { ok: res.status === 0, out: (res.stdout ?? "") + (res.stderr ?? "") };
}

function unitActive(unit) {
  return sh("systemctl", ["--user", "is-active", "--quiet", unit]).ok;
}

function stopUnit(unit) {
  sh("systemctl", ["--user", "stop", unit]);
  sh("systemctl", ["--user", "reset-failed", unit]);
}

function runUnit(unit, args, { env = {}, cwd = REPO, limits = [] } = {}) {
  stopUnit(unit);
  const setenv = Object.entries(env).flatMap(([k, v]) => ["--setenv", `${k}=${v}`]);
  const res = sh("systemd-run", [
    "--user", `--unit=${unit}`, "--collect", "--quiet",
    `--working-directory=${cwd}`, ...limits, ...setenv, ...args,
  ]);
  if (!res.ok) throw new Error(`could not start ${unit}: ${res.out}`);
}

function journal(unit, lines = 40) {
  return sh("journalctl", ["--user", "-u", unit, "-n", String(lines), "--no-pager", "-o", "cat"]).out.trim();
}

function saveState(state) {
  mkdirSync(STATE, { recursive: true });
  writeFileSync(join(STATE, "state.json"), JSON.stringify(state, null, 2));
}

function loadState() {
  const file = join(STATE, "state.json");
  return existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : {};
}

async function viteUp() {
  try {
    return (await fetch(VITE_URL)).ok;
  } catch {
    return false;
  }
}

function webProcessRssMb() {
  const out = sh("ps", ["-C", "WebKitWebProcess", "-o", "rss="]).out;
  return Math.round(out.split(/\s+/).filter(Boolean).reduce((s, n) => s + Number(n), 0) / 1024);
}

// --- WebKit remote inspector --------------------------------------------

async function socketPath() {
  const html = await (await fetch(`http://${INSPECTOR}/`)).text();
  const match = html.match(/\/socket\/\d+\/\d+\/WebPage/);
  if (!match) throw new Error("the app has no inspectable page yet");
  return match[0];
}

/** One connection to the page. Messages go through Target.sendMessageToTarget. */
async function connect() {
  const ws = new WebSocket(`ws://${INSPECTOR}${await socketPath()}`);
  let nextId = 0;
  let target = null;
  const pending = new Map();
  const listeners = [];
  const ready = new Promise((resolveReady, rejectReady) => {
    ws.onerror = () => rejectReady(new Error("inspector connection failed"));
    ws.onmessage = (event) => {
      const msg = JSON.parse(event.data);
      if (msg.method === "Target.targetCreated" && !target) {
        target = msg.params.targetInfo.targetId;
        resolveReady();
      } else if (msg.method === "Target.dispatchMessageFromTarget") {
        const inner = JSON.parse(msg.params.message);
        if (inner.id && pending.has(inner.id)) {
          pending.get(inner.id)(inner);
          pending.delete(inner.id);
        } else if (inner.method) {
          listeners.forEach((fn) => fn(inner));
        }
      }
    };
  });
  await Promise.race([ready, sleep(5000).then(() => { throw new Error("inspector did not answer; the page may be hung (check mem)"); })]);

  function call(method, params = {}, timeout = 10000) {
    const id = ++nextId;
    ws.send(JSON.stringify({
      id: ++nextId, method: "Target.sendMessageToTarget",
      params: { targetId: target, message: JSON.stringify({ id, method, params }) },
    }));
    return Promise.race([
      new Promise((r) => pending.set(id, r)),
      sleep(timeout).then(() => { throw new Error(`${method} timed out; the page may be hung (check mem)`); }),
    ]).then((reply) => {
      if (reply.error) throw new Error(`${method}: ${reply.error.message}`);
      return reply.result;
    });
  }

  async function evaluate(expression) {
    const result = await call("Runtime.evaluate", { expression, returnByValue: true });
    if (result.wasThrown) throw new Error(`page threw: ${result.result?.description ?? JSON.stringify(result.result)}`);
    return result.result?.value;
  }

  return { call, evaluate, on: (fn) => listeners.push(fn), close: () => ws.close() };
}

async function withPage(fn) {
  const page = await connect();
  try {
    return await fn(page);
  } finally {
    page.close();
  }
}

const PAGE_TEXT = `JSON.stringify({ url: location.href, text: document.body.innerText })`;

// Finds a button, link, list option, or field by its visible text, its aria-label, its
// <label>, or its placeholder. A field's typed value does not count.
// With `within`, only an element inside the closest box that also holds that
// group's label counts, such as a form row "Scheme:" (`click Sage in Scheme`).
const FIND = (label, within = null) => `(() => {
  const want = ${JSON.stringify(label)}.toLowerCase();
  const group = ${JSON.stringify(within ? groupName(within) : null)};
  const named = (t) => String(t ?? '').trim().replace(/:$/, '').trim().toLowerCase();
  // How many boxes up from n the group's label first shows. Lower is closer.
  const depth = (n) => {
    if (!group) return 0;
    for (let box = n.parentElement, up = 0; box && up < 6; box = box.parentElement, up++) {
      const hit = [...box.querySelectorAll('*')].some((e) => !e.contains(n) && e.children.length === 0 && named(e.textContent) === group);
      if (hit) return up;
    }
    return Infinity;
  };
  const all = [...document.querySelectorAll('button, a, [role=button], [role=option], input, textarea, select, label')];
  const names = (n) => {
    const field = ['INPUT', 'TEXTAREA', 'SELECT'].includes(n.tagName);
    return [
      n.getAttribute('aria-label'),
      field ? [...(n.labels || [])].map((l) => l.innerText).join(' ') : n.innerText,
      n.placeholder,
      !field ? n.value : null,
    ].filter(Boolean).map((t) => t.trim().toLowerCase());
  };
  // Of the elements with that name, the one closest to the group's label wins.
  const closest = (list) => list.map((n) => [depth(n), n]).filter(([d]) => d < Infinity).sort((a, b) => a[0] - b[0])[0]?.[1];
  const node =
    closest(all.filter((n) => names(n).includes(want))) || closest(all.filter((n) => names(n).some((t) => t.includes(want))));
  if (!node) return null;
  return node.tagName === 'LABEL' && node.control ? node.control : node;
})()`;

// Sets a field's value the way React sees a user's typing.
const SET = (label, value) => `(() => {
  const n = ${FIND(label)};
  if (!n || !('value' in n)) return false;
  const proto = n.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : n.tagName === 'SELECT' ? HTMLSelectElement.prototype : HTMLInputElement.prototype;
  Object.getOwnPropertyDescriptor(proto, 'value').set.call(n, ${JSON.stringify(value)});
  n.dispatchEvent(new Event('input', { bubbles: true }));
  n.dispatchEvent(new Event('change', { bubbles: true }));
  return true;
})()`;

// The tallest box that scrolls, and how far one window moves it.
const SCROLLER = `(() => {
  let best = document.scrollingElement;
  let tallest = 0;
  for (const e of document.querySelectorAll('*')) {
    const s = getComputedStyle(e);
    const scrolls = /(auto|scroll)/.test(s.overflowY) && e.scrollHeight > e.clientHeight + 1;
    if (scrolls && e.clientHeight > tallest) { best = e; tallest = e.clientHeight; }
  }
  window.__pageBox = best;
  const r = best === document.scrollingElement ? { left: 0, top: 0, width: innerWidth, height: innerHeight } : best.getBoundingClientRect();
  return JSON.stringify({ max: best.scrollHeight - best.clientHeight, step: best.clientHeight,
    box: [r.left, r.top, r.width, Math.min(r.height, best.clientHeight)].map(Math.round) });
})()`;
const SCROLL_TO = "(top) => { window.__pageBox.scrollTop = top; }";

// Anything wider than the window that is not inside a box that scrolls (APP-25).
const FITS = `(() => {
  const w = innerWidth;
  const out = [];
  const scrolls = (e) => {
    for (let p = e.parentElement; p && p !== document.body; p = p.parentElement) {
      const s = getComputedStyle(p);
      if (/(auto|scroll)/.test(s.overflowX) && p.clientWidth < w - 50) return true;
    }
    return false;
  };
  for (const e of document.querySelectorAll('body *')) {
    const s = getComputedStyle(e);
    if (s.display === 'none' || s.position === 'fixed') continue;
    const r = e.getBoundingClientRect();
    if (r.width && r.right > w + 1 && !scrolls(e)) out.push(e.tagName.toLowerCase() + ' "' + (e.innerText || '').trim().slice(0, 40) + '" +' + Math.round(r.right - w) + 'px');
  }
  return JSON.stringify(out.slice(0, 8));
})()`;

/** Split one step into words, keeping "quoted words" together. */
function words(step) {
  const out = [];
  const re = /"((?:[^"\\]|\\.)*)"|'([^']*)'|(\S+)/g;
  for (const m of step.matchAll(re)) out.push(m[1] !== undefined ? m[1].replace(/\\"/g, '"') : m[2] ?? m[3]);
  return out;
}

// How long since the page last changed, in ms. The first call starts watching.
const QUIET = `(() => {
  if (!window.__dlphQuiet) {
    window.__dlphQuiet = { at: performance.now() };
    new MutationObserver(() => { window.__dlphQuiet.at = performance.now(); })
      .observe(document, { subtree: true, childList: true, characterData: true, attributes: true });
  }
  return performance.now() - window.__dlphQuiet.at;
})()`;

// Wait until the page has not changed for 150 ms, after at least 250 ms so a
// backend reply has time to land. At most 3 s.
async function settle(page, max = 3000) {
  const began = Date.now();
  await page.evaluate(QUIET);
  await sleep(250);
  while (Date.now() - began < max) {
    if ((await page.evaluate(QUIET)) >= 150) break;
    await sleep(50);
  }
  return JSON.parse(await page.evaluate(PAGE_TEXT));
}

function printPage(page) {
  console.log(`url: ${page.url}\n---\n${page.text}`);
}

/** Hold the shared data path while a second instance builds a scenario there. Returns the release. */
async function lockSeenData() {
  const lock = `${SEEN_DATA}.lock`;
  for (let i = 0; i < 1200; i++) {
    try {
      mkdirSync(lock);
      return () => rmSync(lock, { recursive: true, force: true });
    } catch {
      // A lock older than two minutes is left from a stopped run.
      try {
        if (Date.now() - statSync(lock).mtimeMs > 120_000) rmSync(lock, { recursive: true, force: true });
      } catch {}
      await sleep(100);
    }
  }
  throw new Error(`the shared data path stayed locked; remove ${lock} if no run is going`);
}

// --- Commands -----------------------------------------------------------

const commands = {
  /** Start the shared Vite if it is not up, so parallel instances do not each start it. */
  async vite() {
    if (!(await viteUp())) {
      runUnit(UNITS.vite, ["pnpm", "vite", "--port", "1420", "--strictPort"], {
        cwd: join(REPO, "apps/desktop"),
        env: { PATH: process.env.PATH },
      });
      for (let i = 0; i < 40 && !(await viteUp()); i++) await sleep(250);
      if (!(await viteUp())) throw new Error(`Vite did not start:\n${journal(UNITS.vite)}`);
    }
  },

  async start(args) {
    const fresh = args.includes("--fresh");
    const real = args.includes("--real");
    // The window always opens on the user's screen, so they can watch.
    if (args.includes("--virtual")) throw new Error("--virtual was removed: the app always opens on your screen");
    const at = args.indexOf("--scenario");
    const scenario = at >= 0 ? args[at + 1] : null;
    if (at >= 0 && !scenario) throw new Error("usage: start --fresh --scenario <name>; list them with: cargo run -p freeorbit-testdata -- list");
    if (scenario && (!fresh || real)) throw new Error("--scenario needs --fresh, and cannot use --real");
    if (!existsSync(BINARY)) throw new Error(`no app binary at ${BINARY}; run: cargo build -p freeorbit-desktop`);

    const dataHome = real ? null : DATA;
    if (fresh && dataHome) rmSync(dataHome, { recursive: true, force: true });
    if (dataHome) mkdirSync(dataHome, { recursive: true });

    let scenarioToday = null;
    if (scenario) {
      // --cache <dir> builds each scenario once into <dir>/<name> and copies it after, for a run of many starts.
      const cacheAt = args.indexOf("--cache");
      const cached = cacheAt >= 0 ? join(resolve(args[cacheAt + 1]), scenario) : null;
      let out;
      if (cached && existsSync(join(cached, "built.txt"))) {
        out = readFileSync(join(cached, "built.txt"), "utf8");
      } else {
        // Built where the app reads it, since a scenario can keep its own paths, then kept.
        // A run with a cache calls the built tool, since cargo run locks the build folder and parallel apps would wait in turn.
        const tool = cached ? [join(REPO, "target/debug/freeorbit-testdata"), []] : ["cargo", ["run", "--quiet", "-p", "freeorbit-testdata", "--"]];
        // A second instance builds at the shared path, one at a time, and keeps a copy.
        // Not through the private mount: a mail-server scenario runs Podman, which cannot nest in it.
        const where = INSTANCE ? SEEN_DATA : dataHome;
        const unlock = INSTANCE ? await lockSeenData() : () => {};
        try {
          if (INSTANCE) rmSync(APP_DATA(SEEN_DATA), { recursive: true, force: true });
          const res = sh(tool[0], [...tool[1], "scenario", scenario, "--data", APP_DATA(where)], { cwd: REPO });
          if (!res.ok) throw new Error(`scenario ${scenario} failed:\n${res.out.trim()}`);
          out = res.out;
          if (cached) {
            cpSync(APP_DATA(where), join(cached, "data"), { recursive: true });
            writeFileSync(join(cached, "built.txt"), out);
          } else if (INSTANCE) cpSync(APP_DATA(where), APP_DATA(dataHome), { recursive: true });
          if (INSTANCE) rmSync(APP_DATA(SEEN_DATA), { recursive: true, force: true });
        } finally {
          unlock();
        }
      }
      if (cached && !existsSync(APP_DATA(dataHome))) cpSync(join(cached, "data"), APP_DATA(dataHome), { recursive: true });
      console.log(out.trim());
      // A scenario built around a day opens the app on that day, so due dates read as the spec means.
      scenarioToday = out.match(/^today: (\d{4}-\d{2}-\d{2})$/m)?.[1] ?? null;
    }

    await commands.vite();

    const env = { WEBKIT_INSPECTOR_HTTP_SERVER: INSPECTOR, RUST_BACKTRACE: "1" };
    const sizeAt = args.indexOf("--size");
    if (sizeAt >= 0) {
      const size = args[sizeAt + 1];
      if (!/^\d+x\d+$/.test(size ?? "")) throw new Error("usage: start --size 800x560");
      env.FREEORBIT_WINDOW_SIZE = size;
    }
    if (dataHome) env.XDG_DATA_HOME = INSTANCE ? SEEN_DATA : dataHome;
    if (scenarioToday) env.FREEORBIT_TODAY = scenarioToday;
    if (process.env.FREEORBIT_TEST_MODEL) env.FREEORBIT_TEST_MODEL = "1";
    // A scenario can name test settings for the app's start, such as the
    // stand-in's update feed, in its data folder (chunk 35g).
    const testEnv = dataHome ? join(APP_DATA(dataHome), "test-env.json") : null;
    if (testEnv && existsSync(testEnv)) {
      const wanted = JSON.parse(readFileSync(testEnv, "utf8"));
      for (const [key, value] of Object.entries(wanted)) if (/^FREEORBIT_[A-Z_]+$/.test(key)) env[key] = String(value);
      // A cached copy was built in an earlier start, so the stand-in may have stopped since.
      const tool = existsSync(join(REPO, "target/debug/freeorbit-testdata")) ? [join(REPO, "target/debug/freeorbit-testdata"), []] : ["cargo", ["run", "--quiet", "-p", "freeorbit-testdata", "--"]];
      if (wanted.FREEORBIT_TEST_SLOW_IMAP || Object.values(wanted).some((value) => /127\.0\.0\.1:11435|\.lan\b/.test(String(value)))) {
        execFileSync(tool[0], [...tool[1], "model", "start"], { cwd: REPO, stdio: "ignore" });
      }
      // A screen that reads mail live needs the screens' GreenMail up (chunk 35i).
      if (wanted.FREEORBIT_TEST_GREENMAIL) execFileSync(tool[0], [...tool[1], "greenmail", "screen-start"], { cwd: REPO, stdio: "ignore" });
    }
    for (const key of ["WAYLAND_DISPLAY", "DISPLAY", "XDG_RUNTIME_DIR"]) if (process.env[key]) env[key] = process.env[key];
    if (!env.DISPLAY && !env.WAYLAND_DISPLAY) {
      throw new Error("no DISPLAY or WAYLAND_DISPLAY in the environment; open a desktop session first");
    }

    // The private mount needs its mount point to exist.
    if (INSTANCE) mkdirSync(SEEN_DATA, { recursive: true });
    runUnit(UNITS.app, [BINARY], {
      env,
      limits: ["-p", `MemoryMax=${MEMORY_MAX}`, "-p", "MemorySwapMax=0", "-p", `RuntimeMaxSec=${RUNTIME_MAX_SEC}`, ...MOUNT],
    });
    saveState({ dataHome, scenario, today: scenarioToday, startedAt: new Date().toISOString() });

    // The debug build rewrites the TypeScript bindings at launch, which makes
    // Vite reload the page once. Wait for a page that has rendered and stays.
    let last = null;
    for (let i = 0; i < 60; i++) {
      await sleep(500);
      if (!unitActive(UNITS.app)) throw new Error(`the app exited:\n${journal(UNITS.app)}`);
      try {
        const page = await withPage((p) => p.evaluate(PAGE_TEXT).then(JSON.parse));
        if (page.text.trim() && last && page.text === last.text && page.url === last.url) {
          console.log(`started (on your screen${scenarioToday ? `, today ${scenarioToday}` : ""}, data: ${dataHome ?? "real data folder"})`);
          printPage(page);
          return;
        }
        last = page;
      } catch {
        last = null;
      }
    }
    throw new Error(`the page did not settle in 30s (web process ${webProcessRssMb()} MB):\n${journal(UNITS.app)}`);
  },

  async stop() {
    stopUnit(UNITS.app);
    // Other instances may still use Vite and the stand-in model, so only the first one stops them.
    if (!INSTANCE) {
      stopUnit(UNITS.vite);
      stopUnit(UNITS.model);
      spawnSync("podman", ["rm", "-f", "-t", "0", "freeorbit-greenmail-screen"], { stdio: "ignore" });
    }
    console.log("stopped");
  },

  async status() {
    for (const [name, unit] of Object.entries(UNITS)) console.log(`${name}: ${unitActive(unit) ? "running" : "stopped"}`);
    console.log(`vite reachable: ${await viteUp()}`);
    console.log(`web process memory: ${webProcessRssMb()} MB (cap ${MEMORY_MAX})`);
    console.log(`state: ${JSON.stringify(loadState())}`);
  },

  async text() {
    printPage(await withPage((p) => p.evaluate(PAGE_TEXT).then(JSON.parse)));
  },

  async go([hash]) {
    if (!hash) throw new Error('usage: go "#/catalog"');
    printPage(await withPage(async (p) => {
      await p.evaluate(`location.hash = ${JSON.stringify(hash.replace(/^#?/, "#"))}`);
      return settle(p);
    }));
  },

  async click(args) {
    const { label, within } = clickTarget(args);
    if (!label) throw new Error('usage: click "Continue to the catalog" [in <group>]');
    printPage(await withPage(async (p) => {
      const found = await p.evaluate(`(() => { const n = ${FIND(label, within)}; if (!n) return false; n.click(); return true; })()`);
      if (!found) throw new Error(`nothing clickable with text "${label}"`);
      return settle(p);
    }));
  },

  async type([label, value]) {
    if (!label || value === undefined) throw new Error('usage: type "New address" "me@example.com"');
    printPage(await withPage(async (p) => {
      const found = await p.evaluate(SET(label, value));
      if (!found) throw new Error(`no field labelled "${label}"`);
      return settle(p);
    }));
  },

  // Several steps in one call, on one connection. Each step is one argument:
  //   run 'go #/catalog' 'click "Install"' 'expect Installed' 'shot /tmp/a.png'
  // It prints one line per step and stops at the first failure, with the page
  // text for context. Nothing else is printed unless a step asks for it.
  async run(steps) {
    if (steps.length === 0) throw new Error(`usage: run 'go #/catalog' 'click Install' 'expect Installed'
steps: go <#hash> · click <label> [in <group>] · type <label> <value> · expect <text> · until <text> · show <text> · absent <text>
       lines <text> · text · url · eval <js> · wait <ms> · shot [file] · page <file> · fits`);
    await withPage(async (p) => {
      let page = null;
      const current = async () => (page ??= JSON.parse(await p.evaluate(PAGE_TEXT)));
      for (const [n, step] of steps.entries()) {
        const [verb, ...rest] = words(step);
        const tag = `${n + 1}. ${step}`;
        try {
          switch (verb) {
            case "go":
              await p.evaluate(`location.hash = ${JSON.stringify((rest[0] ?? "").replace(/^#?/, "#"))}`);
              page = await settle(p);
              break;
            case "click": {
              const { label, within } = clickTarget(rest);
              const found = await p.evaluate(`(() => { const n = ${FIND(label, within)}; if (!n) return false; n.click(); return true; })()`);
              if (!found) throw new Error(`nothing clickable with text "${label}"${within ? ` in ${within}` : ""}`);
              page = await settle(p);
              break;
            }
            case "type":
            case "set": {
              if (!(await p.evaluate(SET(rest[0] ?? "", rest[1] ?? "")))) throw new Error(`no field labelled "${rest[0]}"`);
              page = await settle(p);
              break;
            }
            case "expect": {
              const want = rest.join(" ");
              if (!(await current()).text.includes(want)) throw new Error(`"${want}" is not on the page`);
              break;
            }
            case "until": {
              // Waits up to 10 s for text that comes later, such as a model's answer.
              const want = rest.join(" ");
              const end = Date.now() + 10_000;
              while (!(page = JSON.parse(await p.evaluate(PAGE_TEXT))).text.includes(want)) {
                if (Date.now() > end) throw new Error(`"${want}" did not show in 10 s`);
                await sleep(100);
              }
              page = await settle(p);
              break;
            }
            case "show": {
              // Scrolls the first element whose own text is this to the top of its scrolling box.
              const want = rest.join(" ");
              const found = await p.evaluate(`(() => {
                const want = ${JSON.stringify(want)}.toLowerCase();
                const reads = (e) => e.textContent.trim().toLowerCase() === want;
                // The innermost element that reads it, in the page before the sidebar and the panel.
                const scope = document.querySelector("main") ?? document.body;
                const hit = [...scope.querySelectorAll("*")].find((e) => reads(e) && ![...e.children].some(reads));
                if (!hit) return false;
                hit.scrollIntoView({ block: "start" });
                return true;
              })()`);
              if (!found) throw new Error(`nothing reads "${want}"`);
              page = await settle(p);
              break;
            }
            case "absent": {
              const want = rest.join(" ");
              if ((await current()).text.includes(want)) throw new Error(`"${want}" is on the page`);
              break;
            }
            case "lines": {
              const want = rest.join(" ").toLowerCase();
              const hits = (await current()).text.split("\n").filter((l) => l.toLowerCase().includes(want));
              console.log(`${tag}\n${hits.map((l) => `   ${l}`).join("\n") || "   (no lines)"}`);
              continue;
            }
            case "text":
              console.log(`${tag}\n${(await current()).text}`);
              continue;
            case "url":
              console.log(`${tag}: ${(await current()).url}`);
              continue;
            case "eval": {
              const value = await p.evaluate(rest.join(" "));
              console.log(`${tag}: ${typeof value === "string" ? value : JSON.stringify(value)}`);
              page = null;
              continue;
            }
            case "wait":
              await sleep(Number(rest[0] ?? 500));
              page = null;
              break;
            case "shot": {
              const out = rest[0] ?? join(STATE, `step-${n + 1}.png`);
              const size = JSON.parse(await p.evaluate("JSON.stringify([innerWidth, innerHeight])"));
              const { dataURL } = await p.call("Page.snapshotRect", { x: 0, y: 0, width: size[0], height: size[1], coordinateSystem: "Viewport" });
              writeFileSync(out, Buffer.from(dataURL.split(",")[1], "base64"));
              console.log(`${tag}: saved ${out} (${size[0]}x${size[1]})`);
              continue;
            }
            case "page": {
              // The whole page: the window's tallest scrolling box, shot a window
              // at a time and joined, so what is below the fold is seen too.
              const out = rest[0];
              if (!out) throw new Error("usage: page <file.png>");
              const box = JSON.parse(await p.evaluate(SCROLLER));
              const parts = [];
              let overlap = 0;
              for (let top = 0, i = 0; ; i++) {
                const at = Math.min(top, box.max);
                overlap = top - at;
                await p.evaluate(`(${SCROLL_TO})(${at})`);
                await sleep(150);
                const size = JSON.parse(await p.evaluate("JSON.stringify([innerWidth, innerHeight])"));
                const { dataURL } = await p.call("Page.snapshotRect", { x: 0, y: 0, width: size[0], height: size[1], coordinateSystem: "Viewport" });
                const part = `${out}.part${i}.png`;
                writeFileSync(part, Buffer.from(dataURL.split(",")[1], "base64"));
                parts.push(part);
                if (at >= box.max) break;
                top += box.step;
              }
              await p.evaluate(`(${SCROLL_TO})(0)`);
              // The first window shows the whole screen down to the box's foot. The rest show
              // only the box, so the sidebar and the status bar are not repeated.
              const scale = readFileSync(parts[0]).readUInt32BE(16) / JSON.parse(await p.evaluate("innerWidth"));
              const [x, y, w, h] = box.box.map((n) => Math.round(n * scale));
              const args = [];
              args.push("(", parts[0], "-gravity", "northwest", "-crop", `${x + w}x${y + h}+0+0`, "+repage", ")");
              for (const [i, part] of parts.slice(1).entries()) {
                const chop = i === parts.length - 2 ? Math.round(overlap * scale) : 0;
                args.push("(", part, "-gravity", "northwest", "-crop", `${w}x${h - chop}+${x}+${y + chop}`, "+repage", ")");
              }
              // No date chunks, so the same page always gives the same bytes and the same hash.
              const joined = sh("magick", [...args, "-background", "#000", "-gravity", "east", "-append", "-define", "png:exclude-chunks=date,time", out]);
              for (const part of parts) rmSync(part, { force: true });
              if (!joined.ok) throw new Error(`magick could not join the shots:\n${joined.out}`);
              console.log(`${tag}: saved ${out} (${parts.length} windows)`);
              page = null;
              continue;
            }
            case "fits": {
              const wide = JSON.parse(await p.evaluate(FITS));
              if (wide.length) throw new Error(`wider than the window: ${wide.join("; ")}`);
              break;
            }
            default:
              throw new Error(`no step "${verb}"`);
          }
          console.log(`ok ${tag}`);
        } catch (err) {
          console.log(`FAIL ${tag}: ${err.message}`);
          const now = await current().catch(() => null);
          if (now) console.log(`url: ${now.url}\n---\n${now.text.split("\n").slice(0, 40).join("\n")}`);
          process.exitCode = 1;
          return;
        }
      }
      console.log(`url: ${(await current()).url}`);
    });
  },

  async eval([expression]) {
    if (!expression) throw new Error('usage: eval "document.title"');
    const value = await withPage((p) => p.evaluate(expression));
    console.log(typeof value === "string" ? value : JSON.stringify(value, null, 2));
  },

  async console() {
    await withPage(async (p) => {
      const messages = [];
      p.on((msg) => {
        if (msg.method === "Console.messageAdded") messages.push(msg.params.message);
      });
      await p.call("Console.enable");
      await sleep(500);
      if (messages.length === 0) console.log("no console messages");
      for (const m of messages) console.log(`[${m.level}] ${m.text}${m.url ? `  (${m.url}:${m.line})` : ""}`);
    });
  },

  async screenshot([out = join(STATE, "screenshot.png")]) {
    await withPage(async (p) => {
      const size = await p.evaluate("JSON.stringify([innerWidth, innerHeight])").then(JSON.parse);
      const { dataURL } = await p.call("Page.snapshotRect", {
        x: 0, y: 0, width: size[0], height: size[1], coordinateSystem: "Viewport",
      });
      writeFileSync(out, Buffer.from(dataURL.split(",")[1], "base64"));
      console.log(`saved ${out} (${size[0]}x${size[1]})`);
    });
  },

  async mem() {
    console.log(`web process memory: ${webProcessRssMb()} MB (cap ${MEMORY_MAX})`);
  },

  async logs([lines = "60"]) {
    console.log(journal(UNITS.app, Number(lines)) || "no app output");
  },

  async db([which = "app", sql]) {
    const { dataHome } = loadState();
    if (!dataHome) throw new Error("db only reads the throwaway data folder; start without --real");
    const file = which === "app"
      ? join(APP_DATA(dataHome), "app.sqlite")
      : join(APP_DATA(dataHome), "plugins", which, "plugin.sqlite");
    if (!existsSync(file)) throw new Error(`no database at ${file}`);
    const query = sql ?? "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name";
    console.log(execFileSync("sqlite3", ["-header", "-column", file, query], { encoding: "utf8" }).trim() || "(no rows)");
  },

  async reset() {
    stopUnit(UNITS.app);
    rmSync(DATA, { recursive: true, force: true });
    console.log(`removed ${DATA}; start again to get a fresh install`);
  },
};

const [name, ...rest] = process.argv.slice(2);
if (!name || !commands[name]) {
  console.log(`usage: app.mjs <${Object.keys(commands).join("|")}> [args]`);
  process.exit(name ? 1 : 0);
}
try {
  await commands[name](rest);
  // Exit now. A request's timeout timer would otherwise keep Node alive for
  // up to 10 s after the command finished.
  process.exit(process.exitCode ?? 0);
} catch (err) {
  console.error(`error: ${err.message}`);
  process.exit(1);
}
