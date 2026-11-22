import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { standing, writeOrCheck } from "./generated.mjs";

test("a generated file is current, stale, or missing, and the check never writes (TEST-055)", () => {
  const path = join(mkdtempSync(join(tmpdir(), "generated-")), "kit.css");
  const ask = (built, check) => writeOrCheck({ path, built, check, name: "kit.css", command: "pnpm design:kit" });

  assert.equal(standing(path, "a"), "missing");
  assert.deepEqual(ask("a", true), { ok: false, line: "kit.css is missing. Run pnpm design:kit and commit it." });

  assert.deepEqual(ask("a", false), { ok: true, line: "Wrote kit.css." });
  assert.equal(readFileSync(path, "utf8"), "a");
  assert.deepEqual(ask("a", true), { ok: true, line: "kit.css is in step." });

  writeFileSync(path, "edited by hand");
  assert.deepEqual(ask("a", true), { ok: false, line: "kit.css is out of date. Run pnpm design:kit and commit it." });
  assert.equal(readFileSync(path, "utf8"), "edited by hand", "a check leaves the file as it is");
});
