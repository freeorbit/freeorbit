// GM-41.12, D-GM-136: an everyday build has none of Add to shipped catalog,
// no control, text, or code; `pnpm dev`'s flag brings it in. Builds the UI
// bundle both ways into a temporary folder and reads it.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const TRACES = ["shipped catalog", "uplink_ship", "Developer build", "Ship · ", "Side panel, edited"];

function bundle(env) {
  const out = mkdtempSync(join(tmpdir(), "freeorbit-dev-catalog-"));
  try {
    const run = spawnSync("pnpm", ["-s", "exec", "vite", "build", "--logLevel", "error", "--outDir", out], {
      cwd: join(root, "apps", "desktop"),
      env: { ...process.env, FREEORBIT_DEV_CATALOG: env },
      encoding: "utf8",
    });
    assert.equal(run.status, 0, run.stderr);
    const files = readdirSync(out, { recursive: true }).filter((name) => String(name).endsWith(".js"));
    return files.map((name) => readFileSync(join(out, String(name)), "utf8")).join("\n");
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
}

test("an everyday bundle has no trace of Add to shipped catalog, and the dev one has it", () => {
  const everyday = bundle("");
  for (const trace of TRACES) assert.ok(!everyday.includes(trace), `the everyday bundle holds "${trace}"`);
  const dev = bundle("1");
  assert.ok(dev.includes("Add to shipped catalog"), "the dev bundle lacks the button");
});

test("the everyday bindings name no developer command", () => {
  const bindings = readFileSync(join(root, "packages", "plugin-client", "src", "bindings.ts"), "utf8");
  assert.ok(!bindings.includes("uplink_ship"));
  const dev = readFileSync(join(root, "packages", "plugin-client", "src", "dev-bindings.ts"), "utf8");
  assert.ok(dev.includes("uplink_ship_write"));
});
