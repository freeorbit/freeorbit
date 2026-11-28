import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { sync } from "./sync.mjs";

function fixture() {
  const root = mkdtempSync(join(tmpdir(), "site-sync-"));
  const built = join(root, "dist");
  const dest = join(root, "pages");
  mkdirSync(join(built, "_astro"), { recursive: true });
  writeFileSync(join(built, "index.html"), "new home");
  writeFileSync(join(built, "_astro", "a.css"), "css");
  mkdirSync(join(dest, "app"), { recursive: true });
  mkdirSync(join(dest, "old"), { recursive: true });
  writeFileSync(join(dest, "CNAME"), "freeorbit.org\n");
  writeFileSync(join(dest, ".nojekyll"), "");
  writeFileSync(join(dest, "app", "latest.json"), '{"version":"1.0.0"}');
  writeFileSync(join(dest, "index.html"), "old home");
  writeFileSync(join(dest, "old", "page.html"), "stale");
  return { built, dest };
}

test("replaces the old pages and keeps CNAME and the update feed", () => {
  const { built, dest } = fixture();
  sync(built, dest);
  assert.equal(readFileSync(join(dest, "index.html"), "utf8"), "new home");
  assert.equal(readFileSync(join(dest, "_astro", "a.css"), "utf8"), "css");
  assert.equal(existsSync(join(dest, "old")), false);
  assert.equal(readFileSync(join(dest, "CNAME"), "utf8"), "freeorbit.org\n");
  assert.equal(readFileSync(join(dest, "app", "latest.json"), "utf8"), '{"version":"1.0.0"}');
  assert.equal(existsSync(join(dest, ".nojekyll")), true);
});

test("refuses a build that would replace the update feed, changing nothing", () => {
  const { built, dest } = fixture();
  mkdirSync(join(built, "app"));
  writeFileSync(join(built, "app", "latest.json"), "{}");
  assert.throws(() => sync(built, dest), /app/);
  assert.equal(readFileSync(join(dest, "index.html"), "utf8"), "old home");
  assert.equal(readFileSync(join(dest, "app", "latest.json"), "utf8"), '{"version":"1.0.0"}');
});

test("refuses a folder that is not the site repo", () => {
  const { built, dest } = fixture();
  assert.throws(() => sync(built, built), /CNAME/);
  assert.equal(readFileSync(join(dest, "index.html"), "utf8"), "old home");
});
