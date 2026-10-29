#!/usr/bin/env node
// Drives the Dealphabet desktop app for an agent: start it safely, read and
// act on the page through WebKit's remote inspector, then stop it.
// Run from anywhere; it finds the repo from its own path. See ../SKILL.md.

import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const REPO = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
const STATE = "/tmp/dealphabet-agent";
const DATA = join(STATE, "data");
const APP_DATA = (base) => join(base, "app.dealphabet.desktop");
const BINARY = join(REPO, "target/debug/dealphabet-desktop");
const INSPECTOR = "127.0.0.1:9333";
const DISPLAY = ":99";
const VITE_URL = "http://localhost:1420/";
const UNITS = { xvfb: "dealphabet-agent-xvfb", vite: "dealphabet-agent-vite", app: "dealphabet-agent-app" };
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

// Finds a button, link, or labelled field whose visible text contains the label.
const FIND = (label) => `(() => {
  const want = ${JSON.stringify(label)}.toLowerCase();
  const nodes = [...document.querySelectorAll('button, a, [role=button], input, textarea, select, label')];
  const text = (n) => (n.innerText || n.value || n.getAttribute('aria-label') || n.placeholder || '').trim().toLowerCase();
  const exact = nodes.find((n) => text(n) === want);
  const node = exact || nodes.find((n) => text(n).includes(want));
  if (!node) return null;
  return node.tagName === 'LABEL' && node.control ? node.control : node;
})()`;

async function settle(page, ms = 800) {
  await sleep(ms);
  return JSON.parse(await page.evaluate(PAGE_TEXT));
}

function printPage(page) {
  console.log(`url: ${page.url}\n---\n${page.text}`);
}

// --- Commands -----------------------------------------------------------

const commands = {
  async start(args) {
    const fresh = args.includes("--fresh");
    const real = args.includes("--real");
    const virtual = args.includes("--virtual");
    if (args.includes("--visible") && virtual) throw new Error("use either --visible or --virtual, not both");
    const visible = !virtual;
    const at = args.indexOf("--scenario");
    const scenario = at >= 0 ? args[at + 1] : null;
    if (at >= 0 && !scenario) throw new Error("usage: start --fresh --scenario <name>; list them with: cargo run -p dealphabet-testdata -- list");
    if (scenario && (!fresh || real)) throw new Error("--scenario needs --fresh, and cannot use --real");
    if (!existsSync(BINARY)) throw new Error(`no app binary at ${BINARY}; run: cargo build -p dealphabet-desktop`);

    const dataHome = real ? null : DATA;
    if (fresh && dataHome) rmSync(dataHome, { recursive: true, force: true });
    if (dataHome) mkdirSync(dataHome, { recursive: true });
    if (scenario) {
      const res = sh("cargo", ["run", "--quiet", "-p", "dealphabet-testdata", "--", "scenario", scenario, "--data", APP_DATA(dataHome)], { cwd: REPO });
      if (!res.ok) throw new Error(`scenario ${scenario} failed:\n${res.out.trim()}`);
      console.log(res.out.trim());
    }

    if (!(await viteUp())) {
      runUnit(UNITS.vite, ["pnpm", "vite", "--port", "1420", "--strictPort"], {
        cwd: join(REPO, "apps/desktop"),
        env: { PATH: process.env.PATH },
      });
      for (let i = 0; i < 40 && !(await viteUp()); i++) await sleep(250);
      if (!(await viteUp())) throw new Error(`Vite did not start:\n${journal(UNITS.vite)}`);
    }

    const env = { WEBKIT_INSPECTOR_HTTP_SERVER: INSPECTOR, RUST_BACKTRACE: "1" };
    const sizeAt = args.indexOf("--size");
    if (sizeAt >= 0) {
      const size = args[sizeAt + 1];
      if (!/^\d+x\d+$/.test(size ?? "")) throw new Error("usage: start --size 800x560");
      env.DEALPHABET_WINDOW_SIZE = size;
    }
    if (dataHome) env.XDG_DATA_HOME = dataHome;
    if (visible) {
      for (const key of ["WAYLAND_DISPLAY", "DISPLAY", "XDG_RUNTIME_DIR"]) if (process.env[key]) env[key] = process.env[key];
      if (!env.DISPLAY && !env.WAYLAND_DISPLAY) {
        throw new Error("no DISPLAY or WAYLAND_DISPLAY in the environment; open a desktop session, or start with --virtual");
      }
    } else {
      if (!existsSync("/usr/bin/Xvfb")) throw new Error("Xvfb is not installed; install: sudo pacman -S xorg-server-xvfb");
      if (!unitActive(UNITS.xvfb)) {
        runUnit(UNITS.xvfb, ["/usr/bin/Xvfb", DISPLAY, "-screen", "0", "1280x800x24", "-nolisten", "tcp"]);
        await sleep(500);
      }
      Object.assign(env, { DISPLAY, GDK_BACKEND: "x11", WAYLAND_DISPLAY: "" });
    }

    runUnit(UNITS.app, [BINARY], {
      env,
      limits: ["-p", `MemoryMax=${MEMORY_MAX}`, "-p", "MemorySwapMax=0", "-p", `RuntimeMaxSec=${RUNTIME_MAX_SEC}`],
    });
    saveState({ dataHome, visible, scenario, startedAt: new Date().toISOString() });

    // The debug build rewrites the TypeScript bindings at launch, which makes
    // Vite reload the page once. Wait for a page that has rendered and stays.
    let last = null;
    for (let i = 0; i < 60; i++) {
      await sleep(500);
      if (!unitActive(UNITS.app)) throw new Error(`the app exited:\n${journal(UNITS.app)}`);
      try {
        const page = await withPage((p) => p.evaluate(PAGE_TEXT).then(JSON.parse));
        if (page.text.trim() && last && page.text === last.text && page.url === last.url) {
          console.log(`started (${visible ? "visible window" : `virtual display ${DISPLAY}`}, data: ${dataHome ?? "real data folder"})`);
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
    stopUnit(UNITS.vite);
    stopUnit(UNITS.xvfb);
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

  async click([label]) {
    if (!label) throw new Error('usage: click "Continue to the catalog"');
    printPage(await withPage(async (p) => {
      const found = await p.evaluate(`(() => { const n = ${FIND(label)}; if (!n) return false; n.click(); return true; })()`);
      if (!found) throw new Error(`nothing clickable with text "${label}"`);
      return settle(p);
    }));
  },

  async type([label, value]) {
    if (!label || value === undefined) throw new Error('usage: type "New address" "me@example.com"');
    printPage(await withPage(async (p) => {
      const found = await p.evaluate(`(() => {
        const n = ${FIND(label)};
        if (!n || !('value' in n)) return false;
        const proto = n.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : n.tagName === 'SELECT' ? HTMLSelectElement.prototype : HTMLInputElement.prototype;
        Object.getOwnPropertyDescriptor(proto, 'value').set.call(n, ${JSON.stringify(value)});
        n.dispatchEvent(new Event('input', { bubbles: true }));
        n.dispatchEvent(new Event('change', { bubbles: true }));
        return true;
      })()`);
      if (!found) throw new Error(`no field labelled "${label}"`);
      return settle(p, 400);
    }));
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
} catch (err) {
  console.error(`error: ${err.message}`);
  process.exit(1);
}
