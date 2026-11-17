// PERF-001, D-APP-078: no Tauri command that reads app state runs on the main
// thread or on the async runtime's workers. Such a command is an `async fn`
// whose body goes through `commands::blocking` or `blocking_app`, so it waits
// on storage and job locks on the blocking pool. This fails:
// - a plain `fn` command taking `State`, unless its doc comment says it
//   "reads memory only";
// - an `async fn` command that takes `State` or reads `.state::<…>()`, and
//   never calls the helper (TEST-044);
// - a bare `spawn_blocking` outside the helper, whose failed join would reach
//   the user as task internals (ERR-075).

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const commands = join(root, "apps", "desktop", "src-tauri", "src", "commands");
const HELPER = "mod.rs";

/** Each command in `source`: its doc, whether it is async, name, arguments, and body. */
function commandsIn(source) {
  const pattern = /((?:\/\/\/[^\n]*\n)*)#\[tauri::command[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*pub (async )?fn (\w+)\(([^)]*)\)/g;
  const found = [...source.matchAll(pattern)];
  return found.map((match, n) => ({
    doc: match[1].replace(/\n\/\/\/ ?/g, " "),
    isAsync: Boolean(match[2]),
    name: match[3],
    args: match[4],
    body: source.slice(match.index + match[0].length, found[n + 1]?.index ?? source.length),
  }));
}

/** The commands in `source` that can wait on app state off the blocking pool. */
export function blockingCommands(source) {
  return commandsIn(source)
    .filter(({ doc, isAsync, args, body }) => {
      const readsState = /\bState</.test(args) || /\.state::</.test(body);
      if (!isAsync) return /\bState</.test(args) && !/reads memory only/i.test(doc);
      return readsState && !/\bblocking(_app)?\(/.test(body);
    })
    .map(({ name }) => name);
}

test("a command that can wait on app state off the pool is found", () => {
  const source = [
    "#[tauri::command]\n#[specta::specta]\npub fn slow(core: State<'_, Core>) -> Result<(), CommandError> {}",
    "#[tauri::command]\n#[specta::specta]\npub async fn fine(app: AppHandle) -> Result<(), CommandError> {\n    blocking(app, move |core| Ok(())).await\n}",
    "#[tauri::command]\npub fn plain(name: String) -> String {}",
    "/// The folder. Reads memory\n/// only, so it stays.\n#[tauri::command]\npub fn info(core: State<'_, Core>) -> Info {}",
    "#[tauri::command]\npub async fn inline(core: State<'_, Core>) -> Result<(), CommandError> {\n    core.jobs()?;\n}",
    "#[tauri::command]\npub async fn reads(app: AppHandle) -> Result<(), CommandError> {\n    app.state::<Core>().jobs()?;\n}",
  ].join("\n");
  assert.deepEqual(blockingCommands(source), ["slow", "inline", "reads"]);
});

test("every command that reads app state runs on the blocking pool", () => {
  const files = readdirSync(commands, { recursive: true }).filter((name) => String(name).endsWith(".rs"));
  const found = [];
  for (const name of files) {
    const source = readFileSync(join(commands, String(name)), "utf8");
    const where = relative(root, join(commands, String(name)));
    for (const command of blockingCommands(source)) found.push(`${where}: ${command}`);
    if (String(name) !== HELPER && /spawn_blocking/.test(source)) found.push(`${where}: a bare spawn_blocking`);
  }
  assert.deepEqual(found, [], "run each through commands::blocking or blocking_app");
});
