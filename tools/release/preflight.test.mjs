import assert from "node:assert/strict";
import { test } from "node:test";

import { blockingFindings, changesSince, compare, externalPackages, lastReviewed, latestVersion, nextVersions } from "./preflight.mjs";

const versions = (list) => list.map(({ version }) => version);

test("versions order with a pre-release before its final version", () => {
  assert.deepEqual(["0.2.0", "0.1.0", "0.2.0-rc.10", "0.2.0-rc.2", "0.10.0-rc.1"].sort(compare), ["0.1.0", "0.2.0-rc.2", "0.2.0-rc.10", "0.2.0", "0.10.0-rc.1"]);
  assert.equal(latestVersion(["v0.1.0-rc.1", "v0.1.0-rc.2", "nightly", "v0.1"]), "0.1.0-rc.2");
  assert.equal(latestVersion([]), null);
});

test("an open pre-release line continues, promotes, or starts a new line", () => {
  const next = nextVersions("0.1.0-rc.2");
  assert.deepEqual(versions(next.preRelease), ["0.1.0-rc.3", "0.2.0-rc.1", "1.0.0-rc.1"]);
  assert.deepEqual(versions(next.stable), ["0.1.0"]);
});

test("after a stable version, only a new pre-release line may follow", () => {
  const next = nextVersions("0.2.0");
  assert.deepEqual(versions(next.preRelease), ["0.2.1-rc.1", "0.3.0-rc.1", "1.0.0-rc.1"]);
  assert.deepEqual(next.stable, []);
  assert.deepEqual(versions(nextVersions(null).preRelease), ["0.1.0-rc.1"]);
});

test("only open Critical and High findings block, and the last review is read", () => {
  const summary = [
    "# Review ledger",
    "- **Last reviewed:** 80d37ae on 2026-11-05, diff.",
    "- **Deep reviewed:** 1e86540 on 2026-11-01.",
    "",
    "## Open (2)",
    "",
    "| ID | Severity | Status | Title | Where |",
    "| --- | --- | --- | --- | --- |",
    "| [SEC-050](../docs/log/review/findings.md#sec-050) | High | deferred | A path escapes | a.rs:1 |",
    "| [MOD-071](../docs/log/review/reviews/2026-11-05-app--x.md#mod-071) | Low | deferred | Too long | b.tsx:3 |",
    "",
    "## Fixed, waiting for review (1)",
    "",
    "| [SEC-051](#sec-051) | Critical | fixed | Fixed already | c.rs:1 |",
  ].join("\n");
  assert.deepEqual(blockingFindings(summary), ["SEC-050 (High, deferred): A path escapes"]);
  assert.equal(lastReviewed(summary), "80d37ae");
  assert.deepEqual(blockingFindings("# Review ledger\n\n- **Last reviewed:** none\n"), []);
});

const LOCK = (own, dep) => `version = 4\n\n[[package]]\nname = "app"\nversion = "${own}"\n\n[[package]]\nname = "serde"\nversion = "${dep}"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n`;

test("a stable version may differ from its pre-release only in its version, the changelog, and files no build reads", () => {
  const kinds = new Map([["Cargo.toml", "cargo"], ["apps/desktop/package.json", "json"]]);
  const cargo = (version, extra = "") => `[workspace.package]\nversion = "${version}"\n${extra}`;
  const json = (version) => `{\n  "version": "${version}"\n}\n`;
  const fine = [
    { path: "Cargo.toml", before: cargo("0.2.0-rc.1"), after: cargo("0.2.0") },
    { path: "apps/desktop/package.json", before: json("0.2.0-rc.1"), after: json("0.2.0") },
    { path: "Cargo.lock", before: LOCK("0.2.0-rc.1", "1.0.0"), after: LOCK("0.2.0", "1.0.0") },
    { path: "CHANGELOG.md", before: "a", after: "b" },
    { path: "docs/log/decisions/workflow.md", before: "a", after: "b" },
    { path: "README.md", before: "a", after: "b" },
  ];
  assert.deepEqual(changesSince(fine, kinds, "0.2.0-rc.1", "0.2.0"), []);
  const built = [
    { path: "Cargo.toml", before: cargo("0.2.0-rc.1"), after: cargo("0.2.0", "edition = \"2024\"\n") },
    { path: "Cargo.lock", before: LOCK("0.2.0-rc.1", "1.0.0"), after: LOCK("0.2.0", "1.0.1") },
    { path: "crates/core/src/lib.rs", before: "a", after: "b" },
    { path: "plugins/uplink/README.md", before: "a", after: null },
  ];
  assert.deepEqual(
    changesSince(built, kinds, "0.2.0-rc.1", "0.2.0").map((problem) => problem.split(" ")[0]),
    ["Cargo.toml", "Cargo.lock", "crates/core/src/lib.rs", "plugins/uplink/README.md"],
  );
  assert.equal(externalPackages(LOCK("1", "2")).length, 1);
});
