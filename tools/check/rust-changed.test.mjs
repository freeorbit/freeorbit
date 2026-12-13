import assert from "node:assert/strict";
import { test } from "node:test";

import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { changedFiles, touchedPackages, underFullCheck, withDependents } from "./rust-changed.mjs";

const packages = [
  { name: "freeorbit-core", dir: "crates/core" },
  { name: "freeorbit-uplink", dir: "plugins/uplink/backend" },
  { name: "freeorbit-companies", dir: "plugins/downlink/tools/companies" },
  { name: "freeorbit-downlink", dir: "plugins/downlink/backend" },
  { name: "freeorbit-testdata", dir: "tools/testdata" },
];

test("a file belongs to the package whose folder holds it", () => {
  const files = ["crates/core/src/lib.rs", "crates/core/tests/chat.rs", "tools/testdata/src/greenmail.rs"];
  assert.deepEqual(touchedPackages(files, packages), ["freeorbit-core", "freeorbit-testdata"]);
});

test("a change runs each package that depends on it, directly or not", () => {
  const graph = [
    { name: "core", deps: [] },
    { name: "uplink", deps: ["core"] },
    { name: "testdata-base", deps: ["core", "uplink"] },
    { name: "testdata-uplink", deps: ["testdata-base", "uplink"] },
    { name: "catalog", deps: ["uplink", "testdata-uplink"] },
    { name: "desktop", deps: ["core"] },
  ];
  assert.deepEqual(withDependents(["uplink"], graph), ["catalog", "testdata-base", "testdata-uplink", "uplink"]);
  assert.deepEqual(withDependents(["catalog"], graph), ["catalog"]);
  assert.equal(withDependents(["core"], graph).length, graph.length);
});

test("a package inside another package's folder is told apart", () => {
  assert.deepEqual(touchedPackages(["plugins/downlink/tools/companies/src/main.rs"], packages), ["freeorbit-companies"]);
});

test("files outside every package touch none", () => {
  assert.deepEqual(touchedPackages(["docs/README.md", "plugins/uplink/ui/src/a.ts", "crates/corex/a.rs"], packages), []);
});

test("a plugin's data, fixtures, or manifest touches every package in that plugin", () => {
  const both = ["freeorbit-companies", "freeorbit-downlink"];
  assert.deepEqual(touchedPackages(["plugins/downlink/data/laws/gdpr.toml"], packages), both);
  assert.deepEqual(touchedPackages(["plugins/downlink/testdata/fixtures/d17-manifest.json"], packages), both);
  assert.deepEqual(touchedPackages(["plugins/downlink/manifest.toml"], packages), both);
  assert.deepEqual(touchedPackages(["plugins/uplink/data/providers.toml"], packages), ["freeorbit-uplink"]);
  assert.deepEqual(touchedPackages(["plugins/downlink/datas/a.toml", "plugins/downlink/ui/manifest.toml"], packages), []);
});

test("the workspace's own Cargo files touch every package", () => {
  assert.equal(touchedPackages(["Cargo.lock"], packages).length, packages.length);
  assert.deepEqual(touchedPackages(["crates/core/Cargo.toml"], packages), ["freeorbit-core"]);
});

test("a full check above this run is found among the parents", () => {
  const tree = {
    30: { cmdline: ["cargo", "test"], parent: 20 },
    20: { cmdline: ["/bin/sh", "-c", "node tools/check/rust-changed.mjs"], parent: 10 },
    10: { cmdline: ["node", "wf", "check", "--all"], parent: 1 },
  };
  assert.equal(underFullCheck(30, (pid) => tree[pid] ?? null), true);
  tree[10].cmdline = ["node", "wf", "check"];
  assert.equal(underFullCheck(30, (pid) => tree[pid] ?? null), false);
  assert.equal(underFullCheck(30, () => null), false);
});

test("outside a git repository, the changed list is unknown, so every package runs (SEC-090)", () => {
  const dir = mkdtempSync(join(tmpdir(), "rust-changed-"));
  assert.equal(changedFiles(dir, "main"), null);
});
