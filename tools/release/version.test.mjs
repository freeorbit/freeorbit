import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { disagreements, isVersion, lockedWorkspace, readVersion, tagVersion, versionFiles, workspaceFolders, writeVersion } from "./version.mjs";

test("a release version is X.Y.Z or X.Y.Z-rc.N, with no leading zeros", () => {
  for (const good of ["0.1.0", "1.20.3", "0.2.0-rc.1"]) assert.ok(isVersion(good), good);
  for (const bad of ["0.1", "01.2.3", "0.2.0-beta.1", "0.2.0-rc", "v0.1.0", ""]) assert.ok(!isVersion(bad), bad);
});

test("a tag names its version only in the vX.Y.Z form", () => {
  assert.equal(tagVersion("v0.2.0-rc.1"), "0.2.0-rc.1");
  assert.equal(tagVersion("0.2.0"), null);
  assert.equal(tagVersion("v0.2"), null);
});

test("the Cargo version is read and written only in [workspace.package]", () => {
  const text = '[workspace]\nmembers = []\n\n[workspace.package]\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\nversion = "9"\n';
  assert.equal(readVersion(text, "cargo"), "0.1.0");
  const written = writeVersion(text, "cargo", "0.2.0");
  assert.equal(readVersion(written, "cargo"), "0.2.0");
  assert.ok(written.endsWith('[dependencies]\nversion = "9"\n'));
});

test("a JSON version is the top-level one, and nested ones stay", () => {
  const text = '{\n  "name": "x",\n  "version": "0.1.0",\n  "dependencies": {\n    "version": "1"\n  }\n}\n';
  assert.equal(writeVersion(text, "json", "0.2.0"), text.replace('"version": "0.1.0"', '"version": "0.2.0"'));
});

test("a file with no version is refused, not changed", () => {
  assert.throws(() => writeVersion('{\n  "name": "x"\n}\n', "json", "0.2.0"));
});

test("Cargo.lock's workspace crates are the packages with no source", () => {
  const lock = 'version = 4\n\n[[package]]\nname = "app"\nversion = "0.1.0"\n\n[[package]]\nname = "serde"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n';
  assert.deepEqual(lockedWorkspace(lock), [{ name: "app", version: "0.1.0" }]);
});

// APP-34.3: a copy, the lock, or the tag that disagrees stops the build.
test("every copy, the lock, and the tag must match the source", () => {
  const copies = [{ path: "a.json", version: "0.2.0" }, { path: "b.toml", version: "0.1.0" }];
  const locked = [{ name: "app", version: "0.1.0" }];
  assert.deepEqual(disagreements("0.2.0", copies, locked, "v0.2.0-rc.1"), [
    "b.toml has 0.1.0, Cargo.toml has 0.2.0",
    "Cargo.lock has app 0.1.0, run the version set again",
    "tag v0.2.0-rc.1 names 0.2.0-rc.1, Cargo.toml has 0.2.0",
  ]);
  assert.deepEqual(disagreements("0.2.0", copies.slice(0, 1), [], "v0.2.0"), []);
});

test("version files are found in the workspace folders, and a package with no version is left out", () => {
  const root = mkdtempSync(join(tmpdir(), "version-"));
  const files = {
    "apps/desktop/package.json": '{\n  "version": "0.1.0"\n}\n',
    "packages/kit/package.json": '{\n  "name": "kit"\n}\n',
    "plugins/mail/ui/package.json": '{\n  "version": "0.1.0"\n}\n',
    "plugins/mail/manifest.toml": 'version = "0.1.0"\n',
    "site/package.json": '{\n  "version": "0.1.0"\n}\n',
    "pnpm-workspace.yaml": "packages:\n  - apps/*\n  - packages/*\n  - plugins/*/ui\n  - site\n",
  };
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(join(root, path, ".."), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  assert.deepEqual(
    versionFiles(root).map((file) => file.path),
    ["apps/desktop/src-tauri/tauri.conf.json", "apps/desktop/package.json", "plugins/mail/ui/package.json", "site/package.json", "plugins/mail/manifest.toml"],
  );
});

test("the workspace folders are read from pnpm-workspace.yaml, so a new one is never missed (MOD-349)", () => {
  assert.deepEqual(workspaceFolders("packages:\n  - apps/*\n  - 'site'\n\nonlyBuiltDependencies:\n  - esbuild\n"), ["apps/*", "site"]);
  assert.throws(() => workspaceFolders("onlyBuiltDependencies:\n  - esbuild\n"), /lists no packages/);
});
